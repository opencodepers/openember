# Performance

Release benchmark data for 0.30.0 (solver benchmark on `uw5bp8rgty`, real
ffmpeg exports, chunked VDB 300³ round-trip): [docs/benchmarks/v0.30.0.md](benchmarks/v0.30.0.md)
and [docs/benchmarks/v0.30.0.json](benchmarks/v0.30.0.json).

## Hardware GPU data, reported in issue #7 (not measured by this project)

Source: issue #7, RedOct75, 2026-12-27. Windows 11, NVIDIA GeForce RTX 4090,
driver 610.88, Vulkan, OpenEmber v0.26.0 Windows release zip, `hardware_gpu=true`.

| Command | Reported result |
| --- | ---: |
| `benchmark --res 256 --steps 1 --substeps 1 --allow-large --device --json` | 12.87 ms/step |
| same, `--steps 30` | 19.03 ms/step |
| default adaptive substeps (8), `--steps 10` | 90.6 ms/step |

These numbers come from the reporter's machine and v0.26.0 build. They were not
measured by this project and were not re-run on the current release here; this
cloud VM has no hardware GPU. They are recorded as the first hardware data point
for the 256³ solver. No 30 fps or 60 fps target is claimed from them.

## Web and desktop speed pass on the 0.47.0 core (host `uw5bp8rgty`, 2026-12-27)

Shared cloud VM, 4 vCPU (AMD Ryzen 7 3800X), 15 GiB RAM, Ubuntu 24.04, **no
hardware GPU**; the browser runs headless Chromium with software GL
(SwiftShader). Full commands and tables: `docs/measurements/0.47.0-web.1.md`.
No speedup is claimed: this is a measurement pass of the new web code paths.

| Measurement | Result |
| --- | ---: |
| Desktop CPU, release CLI 0.47.0, 64³ 20 steps, 1 substep, 4 threads (3 runs) | 11.99 median ms/step (11.89–12.05) |
| Desktop CPU, same, 128³ 10 steps (3 runs) | 63.41 median ms/step (59.77–65.03) |
| Web worker solver, 32³, Campfire Night single grid, 30 frames | 11.91 ms/frame wall (stepMs 9.4) |
| Web worker solver, 32³, Twin Domain (32³ Main + 16³ Embers), 30 frames | 23.23 ms/frame wall (stepMs 23.2) |
| Web render 1440×900 auto, software GL, mean of 3 draws: Beauty / Emission / Density / Temperature / Velocity / Depth | 176.1 / 125.8 / 117.9 / 147.1 / 122.6 / 130.5 ms |
| Web render, tone maps ACES / Filmic / Reinhard / Linear | 167.6 / 174.7 / 157.1 / 175.0 ms |

The browser check (131/131) measures playback at 32³ auto quality at
9 fps, frame 95 ms, step 10 ms (software GL) in its own run.

## Item 4 RK4, flame sheet and soot column (CI software Vulkan, 2026-12-29)

The shared RK4 advection adds four velocity samples per cell per substep plus one
final field sample; the step coefficient `k` is capped at 0.5 per substep and each RK4
stage and the final sample are clamped within one cell of the source cell for
stability and to stay inside the split-slab halo. The CI job `proof-stills-128` renders
`assets/proofs/flame-sheet-soot.ember` at frame 30, 128³ grid, 1280×720 on the
runner's software Vulkan adapter and asserts `backend == "gpu"` and
`fallback == false`. Timings and the committed still are recorded in
`docs/measurements/0.55.3-desktop.1-item4.md`; no hardware GPU or Unreal result
was run or claimed.

## 128³ proof stills job (CI software Vulkan, 2026-12-29)

CI job `proof-stills-128` builds the `openember` app binary in release and renders
`assets/samples/campfire-night.ember` and `assets/samples/dusk-smoke.ember` at
frame 30, 128³ grid, 1280×720, on the runner's software Vulkan adapter
(llvmpipe, no hardware GPU), then uploads `proof-128/*.png` as artifact
`proof-stills-128`. In CI run 52454885957 the job rendered
`campfire-night_0030.png` (1,331,370 bytes) in 237,474 ms and
`dusk-smoke_0030.png` (603,049 bytes) in 59,850 ms on a software Vulkan
adapter (no hardware GPU claim); the job now also requires `backend == "gpu"`
and `fallback == false` from `--json` before upload. The web build also asserts
that the built `.ember` preset index count matches the repo presets (10: 8
samples + particle-sparks + twin-domain).

## Web solver above 64³ and WebGL 2 post pass (CI headless SwiftShader, 2026-12-29)

Run: PR #52 browser check on a GitHub runner, headless Chromium with software
WebGL (ANGLE Vulkan SwiftShader, no hardware GPU), navigator.deviceMemory 16 GB,
146/146 checks passed. Full record: `docs/measurements/0.55.3-web.1-item3.md`.
No hardware-GPU claim and no speedup claim.

| Measurement | Result |
| --- | ---: |
| Device ceiling | 1,073,741,824 bytes (12.5% of 8 GB cap), max 3D texture 2048 cells/axis, 192 bytes/cell |
| 72³ (373,248 cells) worker load + one step | 362.7 ms/step |
| 256³ refusal | needs 3,221,225,472 bytes > 1,073,741,824 bytes; refused before allocation |
| 32³ worker 64³ one step (worker path) | 254.9 ms solver, 4.2 ms longest main-thread gap |
| 48³ bloom off / on canvas probe | mean 44.33 / 44.63, max 169.67 / 198.33 (RGBA16F) |
| 48³ temporal blend frame 50 → 90 | history 44.63, direct 45.76, blended (0.8 history) 44.85, expected 44.86 |
| Software GL beauty defaults | bloom and temporal off to keep the unchanged 250 ms frame gate; both switches available |

## Solver performance pass, v0.48.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X (4 vCPU), 15 GiB RAM,
Ubuntu 24.04, **no hardware GPU**. Release builds of the v0.47.0 tag
(`6bc3c4180`) and the v0.48.0 working tree, run from the same host. The shared
VM was noisy during the final ABBA runs; all raw runs are listed below and no
speedup is claimed where the ranges overlap. No hardware-GPU number is claimed.
The CPU reference solver is the path measured here; `llvmpipe (LLVM 20.1.2,
256 bits) | Vulkan | Cpu` software Vulkan is labelled software throughout.

### CPU profile before and after (24 frames, 4 warm-up, 1 substep, 4 threads)

Command: `openember profile --backend cpu --threads 4 --res <64|128> --frames 24
--warmup 4 --substeps 1 --json`. Three alternating runs per build, pass medians
of the steady-state aggregate; the table gives the median of those three.

| Grid | Pass | v0.47.0 median ms | v0.48.0 median ms | Move |
| --- | --- | ---: | ---: | ---: |
| 64³ | Advection | 3.559 | 3.592 | +0.9% |
| 64³ | Buoyancy / forces | 2.084 | 2.226 | +6.8% |
| 64³ | Vorticity | 1.972 | 2.043 | +3.6% |
| 64³ | Pressure projection | 7.457 | 5.700 | -23.6% |
| 64³ | Temperature / combustion | 0.132 | 0.126 | -4.5% |
| 64³ | Density | 0.004 | 0.004 | flat |
| 64³ | Simulation total | 16.191 | 15.167 | -6.3% |
| 128³ | Advection | 24.894 | 25.923 | +4.1% |
| 128³ | Buoyancy / forces | 16.163 | 15.458 | -4.4% |
| 128³ | Vorticity | 15.459 | 16.393 | +6.0% |
| 128³ | Pressure projection | 51.333 | 46.531 | -9.4% |
| 128³ | Temperature / combustion | 1.157 | 1.246 | +7.7% |
| 128³ | Density | 0.016 | 0.018 | flat |
| 128³ | Simulation total | 116.844 | 122.277 | +4.6% |

The landed CPU optimisation rewrites the red-black Jacobi sweep with row
slices and peeled x boundaries so the inner loop has no per-cell x bounds
checks, keeping the exact arithmetic order, clamp and finite rules. At 64³ the
pressure pass fell in all three runs (old 6.95, 7.61, 7.46 ms; new 5.26, 5.70,
6.29 ms). At 128³ the pressure median fell 51.333 → 46.531 ms, but the raw
runs overlap (old 49.54, 51.33, 54.16; new 46.53, 70.98, 41.74) and the overall
simulation total overlaps (old 116.84, 115.74, 127.32; new 122.28, 177.98,
104.50). **No overall speedup is claimed at 128³.** A later repeat on the final
binary under heavier shared-VM load was noisier: 64³ pressure 14.958 → 12.176 ms
(simulation 31.215 → 28.510 ms) and 128³ pressure 66.478 → 43.235 ms
(simulation 158.614 → 108.193 ms); the VM load changes between runs, so the
ABBA table below is the overall gate. Unchanged gates: 32³ sums, slab/in-place
GPU parity, seed determinism, golden look/render hashes.

### Thread scaling at 128³

Command: `openember benchmark --backend cpu --threads <1|2|4> --grid 128
--runs 8 --steps 3 --substeps 1 --json`. One invocation per thread count on
`uw5bp8rgty`, 8 measured runs per count, CPU reference solver.

| Threads | Median ms/step | Min | Max | Mean | Speedup vs 1 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 319.03 | 299.56 | 361.57 | 321.39 | 1.00× |
| 2 | 198.19 | 170.95 | 239.89 | 203.70 | 1.61× |
| 4 | 121.71 | 93.36 | 163.78 | 128.73 | 2.62× |

The ranges in this run do not overlap (1 thread 299.56–361.57, 2 threads
170.95–239.89, 4 threads 93.36–163.78), so this table shows real scaling on the
4 vCPU VM. A repeat on the final binary while the shared VM was under variable
load gave medians 299.03 / 226.95 / 242.61 ms (ranges 264.89–343.23,
197.36–322.86, 171.61–397.09) with overlapping ranges, so the cleaner first run
is the table and no hardware-GPU scaling is claimed. The existing red-black
Jacobi pressure solver is already parallel
through the persistent worker pool behind the existing `--threads` /
`OPENEMBER_THREADS` setting; no new setting was added. The determinism gate
`worker_count_does_not_change_the_result_bits` in
`crates/openember-core/tests/cpu_solver.rs` runs a fixed seed at 1, 2 and 4
threads and passes with identical result bits. The GPU backend uses one queue
and shows `1 (GPU queue)` in the Performance panel.

### Goal 2: memory before and after (measured by the accounting test)

Command: `OPENEMBER_GPU_TESTS=1 cargo test -p openember-gpu --test memory -- --nocapture`
with software Vulkan on both the v0.47.0 tag worktree and the v0.48.0 tree. The test prints the number at 128³. v0.47.0 counted three
R32Float field textures and missed the age texture; v0.48.0 counts all four.
Both numbers below are the actual printed output.

| Build | 128³ bytes/cell | 128³ total bytes | 512³ total bytes | 512³ GiB |
| --- | ---: | ---: | ---: | ---: |
| v0.47.0 before (3 textures counted) | 112.8 | 236,640,768 | 15,145,009,152 | 14.10 |
| v0.48.0 after (4 textures counted) | 88.0 | 184,474,112 | 11,806,343,168 | 11.00 |

That is **-24.8 bytes/cell (-22.0%)** on the test's own printed number, or
-28.8 bytes/cell (-24.7%) like-for-like after adding the age texture (+4.0
bytes/cell) to the old accounting. The cut aliases curl x/y/z and magnitude onto
the four advection scratch fields (7 scratch + 4 curl fields become 4 scratch
fields; advection copies its results out before curl writes, and curl is
consumed before the next advection), removing 7 full-grid R32Float fields.

**512³ fit on a 16 GB machine:** the device solver alone needs 11.00 GiB
(11,806,343,168 bytes). The host `Volume` the app steps adds 20 bytes/cell
(density 4, temperature 4, velocity 12) = 2.50 GiB (2,684,354,560 bytes), for
**13.50 GiB (14,490,697,728 bytes)** together. That leaves about 2.5 GiB of a
16 GiB machine for the window, renderer textures, driver overhead and the OS,
so it fits only if the desktop/renderer overhead stays inside that headroom;
it is not a comfortable fit and was **not run** at 512³ on this 15 GiB no-GPU
VM. The v0.47.0 accounting would have projected 14.10 GiB device + 2.50 GiB
host = 16.60 GiB before the renderer, and 17.10 GiB like-for-like with the age
texture counted. The `512³` solver-memory row in the Performance panel shows
the device figure, and `crates/openember-gpu/tests/step_slabs.rs` proves a 512³
grid steps without an allocation failure on software Vulkan.

### Benchmark command with machine, device, grid, median and range

`openember benchmark --grid 128 --runs 8 --json` accepts `--grid` as an alias
of `--res` (disagreeing explicit values fail with an error), runs the benchmark
`--runs` times (default 1, range 1..=100), and prints one JSON object with the
old keys plus `grid`, `runs`, `host`, `machine`, `device`, `median_ms_per_step`,
`min_ms_per_step`, `max_ms_per_step`, `mean_ms_per_step`, `range_ms_per_step`
(`[min, max]`) and `run_ms_per_step` (one entry per run). `ms_per_step` equals
the median. For a GPU run on Cudic's machine:

```sh
openember benchmark --grid 128 --runs 8 --json
```

The default backend uses the GPU device and reports its adapter name in
`device`; `--backend cpu` reports `CPU reference solver`. The JSON shape is
tested in `crates/openember-cli/tests/benchmark.rs`.

### ABBA before and after (release binaries, noisy shared VM)

A = v0.47.0 tag `6bc3c4180`, B = v0.48.0 working tree; one warm-up per build
per workload, then interleaved A/B/B/A pairs while nothing else was started by
this session. CPU: `--backend cpu --threads 4 --substeps 1`; 64³ is 20 steps,
128³ is 10 steps. Software Vulkan: `--backend gpu --device --res 32 --steps 8
--substeps 1 --json`.

| Workload | v0.47.0 before min / median / max ms | v0.48.0 after min / median / max ms | Raw runs (ms) |
| --- | ---: | ---: | --- |
| CPU 64³, 20 steps, 4 threads, 8 runs each | 29.53 / 39.93 / 57.43 | 14.65 / 43.48 / 54.16 | before: 56.32, 37.28, 56.87, 57.43, 42.58, 29.53, 29.68, 36.95; after: 45.48, 42.95, 52.86, 28.32, 54.16, 44.01, 18.22, 14.65 |
| CPU 128³, 10 steps, 4 threads, 6 runs each | 151.53 / 220.87 / 475.36 | 158.74 / 194.94 / 241.37 | before: 181.28, 245.84, 151.53, 475.36, 325.92, 195.89; after: 207.63, 167.39, 241.37, 158.74, 188.44, 201.44 |
| Software Vulkan 32³, 8 device-only steps, 8 runs each | 11.84 / 18.01 / 26.38 | 9.00 / 18.09 / 22.96 | before: 18.13, 17.10, 17.88, 26.38, 11.84, 19.63, 15.34, 18.21; after: 13.08, 22.96, 17.64, 19.92, 18.55, 9.00, 19.50, 16.14 |

All three before/after ranges overlap (64³ 29.53–57.43 vs 14.65–54.16;
128³ 151.53–475.36 vs 158.74–241.37; 32³ 11.84–26.38 vs 9.00–22.96), and the
shared VM was noisy. **No speedup or regression is claimed for the overall
benchmarks.** (An earlier ABBA pass on the same working tree before the
clippy-only parameter-packing refactor also had overlapping ranges: 64³ 26.90 /
76.78 / 121.44 vs 16.03 / 55.24 / 134.34 ms, 128³ 122.07 / 264.51 / 552.88 vs
178.32 / 270.86 / 374.20 ms, 32³ 9.03 / 10.33 / 19.39 vs 10.38 / 15.27 /
23.41 ms; no claim from either pass.) The pressure pass itself improved in the profile at 64³, and the
memory cut is measured by the accounting test above; no hardware GPU or 256³
frame-rate claim is made.

### UI

The existing Performance panel (J) now shows four solver rows above the
step-time breakdown table: **Grid**, **Threads**, **Bytes a cell** and
**512³ solver memory**, with Octicon SVGs only (hash, gear, square, rocket) and
Primer light/dark tokens. Six 1440×900 captures were taken and viewed:
`assets/screenshots/ui_primer_performance_{dark,light}_1440x900.png`,
`ui_primer_statistics_v048_{dark,light}_1440x900.png` and
`ui_primer_sizes_v048_{dark,light}_1440x900.png`. The new controls are covered
by tests in `crates/openember-app/src/profiler_panel.rs` and
`crates/openember-cli/tests/benchmark.rs`.

### Re-measured for the web build 0.48.0-web.1 (host `ca68ikfvwm`, 2026-12-27)

Machine: cloud VM host `ca68ikfvwm`, AMD Ryzen 7 3800X (4 vCPU), 15 GiB RAM,
Ubuntu 24.04, **no hardware GPU**; software Vulkan `llvmpipe (LLVM 20.1.2, 256
bits)` (Mesa 25.2.8, lavapipe). Release CLI built from `0578384` (v0.48.0), and
the same memory test on the `v0.47.0` tag.

- Memory accounting, `OPENEMBER_GPU_TESTS=1 cargo test -p openember-gpu --test memory -- --nocapture`:
  v0.47.0 printed `128³: 112.8 bytes a cell`, `Final 128³: 236640768 bytes`,
  `Huge 512³: 15145009152 bytes`, `Colossal 768³: 51114405888 bytes`; v0.48.0
  printed `128³: 88.0 bytes a cell`, `Final 128³: 184474112 bytes`,
  `Huge 512³: 11,806,343,168 bytes (11.00 GB)`,
  `Colossal 768³: 39,846,408,192 bytes (37.11 GB)` and
  `512³ solver + host volume: 14,490,697,728 bytes (11.00 GB + 2.50 GB = 13.50 GB)`.
- `openember benchmark --backend cpu --threads <1|2|4> --grid 128 --runs 8
  --steps 3 --substeps 1 --json`: 1 thread **173.06 ms/step** median
  (167.72–183.55), 2 threads **101.47 ms** (93.09–124.43), 4 threads
  **74.94 ms** (65.46–157.35); speedups **1.70×** and **2.31×**. The 2- and
  4-thread ranges overlap on this host, so only 4 vs 1 is a clean step here;
  the `uw5bp8rgty` table above is a different host.
- `cargo test -p openember-core --test cpu_solver worker_count_does_not_change_the_result_bits`
  passes.
- Web side (headless Chromium, software GL `ANGLE (Google, Vulkan 1.3.0
  (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)`, 32³,
  solver in the Web Worker, check run 2026-12-27T17:39:31.866Z): the Status
  button **Benchmark solver here** (8 runs × 3 steps, one wasm thread) measured
  median **15.817 ms/step** (min 13.367, max 20.6, mean 16.075; runs 17.133,
  20.6, 17.933, 16.133, 14.5, 13.433, 15.5, 13.367) and
  `benchmarkSolver({runs: 4, steps: 2})` measured median 21.375 ms/step
  (19.85–22.65). Playback at 32³ auto quality: 9 fps, frame 108 ms, step
  14.8 ms. The Status dialog shows the desktop numbers above next to the live
  benchmark; full details are in `docs/measurements/0.48.0-web.1.md`.

### How to send hardware GPU data

The hardware boxes in `docs/ROADMAP.md` (real GPU performance, 30 fps at 256³,
60 fps viewport, and a 512³/768³ app run) stay open until a run on a real GPU
is sent. What to send:

- Desktop: the JSON from `openember benchmark --backend gpu --grid 256 --runs 8
  --steps 1 --substeps 1 --allow-large --json` (fields include `machine`,
  `adapter_name`, `driver`, `device_type`, `hardware_gpu`, `median_ms_per_step`,
  `range_ms_per_step`, `run_ms_per_step`) and `openember --version`.
  `hardware_gpu: true` is required; `fallback: true` or `backend: "cpu"` means
  no GPU adapter was used.
- Web: open <https://opencodepers.github.io/openember/>, Status dialog →
  **Benchmark solver here**, then **Copy hardware report** (or
  `window.__openember.hardwareReport()`). It carries the build, wasm SHA-256,
  WebGL adapter string, grid and the last benchmark.
- Say the grid, substeps, steps and whether the GPU solver or the viewport was
  measured.

## Particle system parity, v0.47.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X (4 vCPU), 15 GiB RAM,
Ubuntu 24.04, **no hardware GPU**. Release builds of the v0.46.0 tag
(`93c8165fd`) and the v0.47.0 working tree, run from separate worktrees and the
same target directory on the same host. Interleaved ABBA runs (A = v0.46.0
before, B = v0.47.0 after), one warmup per build, while nothing else was started
by this session. v0.47.0 adds mesh collider wire loading, sprite shadow
strength packing and particle speed thresholds; the default benchmark path is
the same solver arithmetic, so these runs check that the default benchmark did
not regress. The shared VM was noisier during these runs, so ranges are wider.

### Default solver before and after: CPU

Fixed one substep, 4 worker threads, `--backend cpu --json`. Command shape:

```sh
OPENEMBER_CPU=1 openember benchmark --backend cpu --threads 4 \
  --res 64 --steps 20 --substeps 1 --json
```

### 64³, 20 steps

8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.46.0 before | 20.29 | 23.71 | 24.44 | 33.20 | 24.95, 20.29, 20.83, 23.47, 23.96, 28.43, 20.39, 33.20 |
| v0.47.0 after | 15.76 | 20.07 | 23.11 | 44.31 | 26.97, 15.76, 15.84, 18.48, 23.82, 18.07, 44.31, 21.66 |

### 128³, 10 steps

6 runs each (ABBA order, 3 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.46.0 before | 104.53 | 116.56 | 120.76 | 152.99 | 152.99, 118.35, 116.79, 116.33, 115.58, 104.53 |
| v0.47.0 after | 104.64 | 128.54 | 134.81 | 183.58 | 124.62, 132.36, 124.73, 183.58, 104.64, 138.95 |

### Software Vulkan 32³ device-only steps

`--backend gpu --res 32 --steps 8 --substeps 1 --device --json`. Device:
`llvmpipe (LLVM 20.1.2, 256 bits) | Vulkan | Cpu` on `uw5bp8rgty`, software
Vulkan, no hardware GPU.

### 32³, 8 device-only steps

8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.46.0 before | 8.70 | 10.24 | 10.35 | 12.69 | 11.61, 10.03, 11.12, 10.45, 8.70, 8.91, 12.69, 9.27 |
| v0.47.0 after | 8.22 | 9.99 | 10.04 | 12.45 | 10.82, 11.65, 8.23, 8.22, 10.59, 9.39, 9.01, 12.45 |

| Benchmark | v0.46.0 before median (min-max) | v0.47.0 after median (min-max) | Median move |
| --- | --- | --- | --- |
| CPU 64³, 20 steps, 4 threads, 8 runs | 23.71 ms (20.29-33.20) | 20.07 ms (15.76-44.31) | -3.64 ms (-15.4%) |
| CPU 128³, 10 steps, 4 threads, 6 runs | 116.56 ms (104.53-152.99) | 128.54 ms (104.64-183.58) | +11.98 ms (+10.3%) |
| Software Vulkan 32³, 8 device-only steps, 8 runs | 10.24 ms (8.70-12.69) | 9.99 ms (8.22-12.45) | -0.25 ms (-2.4%) |

All before and after ranges overlap, so **no speedup or regression is claimed**.
No new particle control was optimized, and no particle render-time benchmark
is claimed.

## Render settings and AOVs, v0.46.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X (4 vCPU), 15 GiB RAM,
Ubuntu 24.04, **no hardware GPU**. Release builds of the v0.45.0 tag and the
v0.46.0 working tree, run from separate build directories on the same host.
Interleaved ABBA runs (A = v0.45.0 before, B = v0.46.0 after), one warmup per
build, while nothing else was started by this session. v0.46.0 adds render
controls and new AOV passes; the default benchmark path runs the same solver
arithmetic, so these runs check that the default benchmark did not regress.

### Default solver before and after: CPU

Fixed one substep, 4 worker threads, `--backend cpu --json`. Command shape:

```sh
OPENEMBER_CPU=1 openember-cli benchmark --backend cpu --threads 4 \
  --res 64 --steps 20 --substeps 1 --json
```

### 64³, 20 steps

8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.45.0 before | 15.81 | 16.51 | 17.02 | 19.76 | 17.02, 16.53, 15.81, 18.15, 16.29, 16.14, 19.76, 16.50 |
| v0.46.0 after | 15.47 | 16.99 | 17.03 | 20.11 | 20.11, 17.45, 15.57, 15.47, 16.42, 16.74, 17.27, 17.23 |

### 128³, 10 steps

6 runs each (ABBA order, 3 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.45.0 before | 81.72 | 111.95 | 107.01 | 116.42 | 110.01, 113.90, 104.43, 115.59, 81.72, 116.42 |
| v0.46.0 after | 90.83 | 109.37 | 107.38 | 118.40 | 90.83, 102.55, 107.47, 111.27, 118.40, 113.77 |

### Software Vulkan 32³ device-only steps

`--backend gpu --res 32 --steps 8 --substeps 1 --device --json`. Device:
`llvmpipe (LLVM 20.1.2, 256 bits) | Vulkan | Cpu` on `uw5bp8rgty`, software
Vulkan, no hardware GPU.

### 32³, 8 device-only steps

8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.45.0 before | 7.94 | 9.70 | 10.80 | 18.06 | 7.94, 9.61, 9.52, 11.38, 8.77, 11.34, 18.06, 9.78 |
| v0.46.0 after | 8.77 | 10.40 | 10.32 | 11.95 | 10.49, 8.77, 10.53, 10.31, 9.64, 10.65, 10.22, 11.95 |

| Benchmark | v0.45.0 before median (min-max) | v0.46.0 after median (min-max) | Median move |
| --- | --- | --- | --- |
| CPU 64³, 20 steps, 4 threads, 8 runs | 16.51 ms (15.81-19.76) | 16.99 ms (15.47-20.11) | +0.47 ms (+2.9%) |
| CPU 128³, 10 steps, 4 threads, 6 runs | 111.95 ms (81.72-116.42) | 109.37 ms (90.83-118.40) | -2.59 ms (-2.3%) |
| Software Vulkan 32³, 8 device-only steps, 8 runs | 9.70 ms (7.94-18.06) | 10.40 ms (8.77-11.95) | +0.71 ms (+7.3%) |

All before and after ranges overlap, so **no speedup or regression is claimed**.
No new render control was optimized, and no render-time benchmark is claimed.

## Dynamic simulation, v0.45.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X (4 vCPU), 15 GiB RAM,
Ubuntu 24.04, **no hardware GPU**. Release builds of the v0.44.0 tag and the
v0.45.0 working tree, run from separate build directories on the same host.
Interleaved ABBA runs (A = v0.44.0 before, B = v0.45.0 after) while nothing
else was started by this session. v0.45.0 adds solver controls but keeps the
default path's arithmetic: the default pressure pair still gives two sweeps
per multigrid level on the CPU, sub-grid strength zero still skips the pass and
advection stays Semi-Lagrangian. There is no solver throughput change to
measure, so these runs check that the default benchmark did not regress.

### Default solver before and after: CPU

Fixed one substep, 4 worker threads, `--backend cpu --json`. Command shape:

```sh
OPENEMBER_CPU=1 openember-cli benchmark --backend cpu --threads 4 \
  --res 64 --steps 20 --substeps 1 --json
```

64³, 20 steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.44.0 before | 16.34 | 17.27 | 17.46 | 19.14 | 16.71, 19.14, 18.52, 16.34, 16.70, 17.71, 17.23, 17.31 |
| v0.45.0 after | 14.89 | 17.42 | 17.41 | 19.53 | 16.10, 17.37, 19.53, 16.55, 18.39, 14.89, 18.99, 17.47 |

128³, 10 steps, 6 runs each (ABBA order, 3 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.44.0 before | 111.43 | 119.64 | 117.40 | 120.56 | 119.74, 120.08, 119.53, 111.43, 113.03, 120.56 |
| v0.45.0 after | 108.63 | 115.70 | 115.54 | 121.44 | 121.35, 110.45, 116.75, 121.44, 114.65, 108.63 |

The 64³ median moved +0.15 ms (+0.9%) and the 128³ median moved -3.94 ms
(-3.3%). The before and after ranges overlap widely (64³ before 16.34-19.14,
after 14.89-19.53; 128³ before 111.43-120.56, after 108.63-121.44), so **no
speedup is claimed** and no regression is claimed either. The 64³ medians are
inside each other's ranges and the 128³ spread spans both medians.

### Default solver before and after: software Vulkan

The adapter is **software Vulkan**: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan,
device type Cpu, driver Mesa 25.2.8-0ubuntu0.24.04.5 through lavapipe. It is
not a hardware GPU and no hardware-GPU number is claimed.

```sh
openember-cli benchmark --backend gpu --device --res 32 \
  --steps 8 --substeps 1 --json
```

32³, 8 device-only steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.44.0 before | 8.25 | 9.14 | 9.25 | 10.60 | 8.88, 8.40, 10.03, 9.54, 9.09, 10.60, 9.18, 8.25 |
| v0.45.0 after | 8.03 | 9.39 | 9.73 | 13.37 | 13.37, 8.96, 9.66, 8.03, 10.81, 9.32, 9.47, 8.23 |

The median moved +0.25 ms (+2.7%), inside overlapping ranges (before
8.25-10.60, after 8.03-13.37) and with one 13.37 ms after run outside the
before range. **No speedup is claimed.** The captures and this table are
software Vulkan, not hardware GPU.

New controls change the work when selected: Fast solves fewer pressure
sweeps, Quality more, MacCormack adds a correction pass and sub-grid strength
above zero adds a curl-noise pass. Their cost was not benchmarked separately;
the golden solver hashes and the stability test cover their behaviour.

## Dynamic simulation, v0.44.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X (4 vCPU), 15 GiB RAM,
Ubuntu 24.04, **no hardware GPU**. Release builds of the v0.43.0 tag and the
v0.44.0 working tree, run from separate build directories on the same host.
One warmup run per build, then interleaved ABBA runs (A = v0.43.0 before,
B = v0.44.0 after) while nothing else was started by this session. The shared
VM was busy during this session: runs of the same binary vary by up to about
2.5 times, so the full raw runs and ranges are shown beside the medians. The
default solver path gains slab-parallel non-finite sanitising (4096 cells or
more with more than one worker); the dead zero step skip, slab relaxation and
domain runtime reuse are not reached by the default no-fuel benchmark below.

### Default solver before and after: CPU

Fixed one substep, 4 worker threads, `--backend cpu --json`. Command shape:

```sh
OPENEMBER_CPU=1 openember-cli benchmark --backend cpu --threads 4 \
  --res 64 --steps 20 --substeps 1 --json
```

64³, 20 steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.43.0 before | 19.63 | 23.56 | 30.10 | 48.40 | 48.40, 19.63, 23.46, 39.52, 44.20, 21.62, 20.30, 23.67 |
| v0.44.0 after | 16.53 | 21.08 | 23.71 | 40.55 | 28.89, 23.84, 20.56, 21.61, 40.55, 20.34, 16.53, 17.36 |

128³, 10 steps, 6 runs each (ABBA order, 3 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.43.0 before | 146.09 | 161.52 | 179.11 | 286.98 | 156.94, 166.10, 146.09, 151.19, 167.37, 286.98 |
| v0.44.0 after | 121.49 | 143.62 | 156.58 | 237.62 | 146.23, 154.15, 141.01, 138.96, 121.49, 237.62 |

The 64³ median moved -2.48 ms (-10.5%) and the 128³ median moved -17.90 ms
(-11.1%). The before and after ranges overlap widely at both sizes (the same
binary varies by up to 2.5 times on this shared VM), so **no speedup is
claimed**. The medians are reported as measured; a quiet machine or a longer
run is needed for a tight spread.

### Default solver before and after: software Vulkan

The adapter is **software Vulkan**: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan,
device type Cpu, driver Mesa 25.2.8-0ubuntu0.24.04.5 through lavapipe. It is
not a hardware GPU and no hardware-GPU number is claimed.

```sh
openember-cli benchmark --backend gpu --device --res 32 \
  --steps 8 --substeps 1 --json
```

32³, 8 device-only steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.43.0 before | 16.10 | 18.29 | 19.29 | 24.12 | 17.83, 23.15, 16.78, 21.19, 16.41, 16.10, 24.12, 18.75 |
| v0.44.0 after | 10.09 | 16.61 | 17.55 | 35.07 | 17.25, 10.09, 17.06, 16.72, 16.51, 16.08, 11.61, 35.07 |

The median moved -1.68 ms (-9.2%), inside overlapping ranges (before
16.10-24.12, after 10.09-35.07) with a wider after spread. No speedup is
claimed. The captures and this table are software Vulkan, not hardware GPU.

The domain runtime's allocation and conversion savings are not measured by
this single-domain CLI benchmark. The release notes list what was changed
and what could not keep bit-identical output.

## Render side, v0.43.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X 8-Core Processor
(4 vCPU), 15 GiB RAM, Ubuntu 24.04, **no hardware GPU**. Release builds of the
v0.42.0 tag and the v0.43.0 working tree, run from separate build directories
on the same host. One warmup run per build, then interleaved ABBA runs (A =
v0.42.0 before, B = v0.43.0 after) while nothing else was started by this
session. The shared VM was busy during this session (load average about 1.8
and up to about 3 times variation between runs of the same binary), so the
ranges are shown next to the medians. The release changes the render side
(passes, AOV export, render settings fields) and leaves the default solver
path unchanged; no speedup is claimed.

The v0.43.0 numbers in this session are slower and wider than the v0.42.0
release table because of shared-VM load; compare only the before and after
rows within this table.

### Default solver before and after: CPU

Fixed one substep, 4 worker threads, `--backend cpu --json`. Command shape:

```sh
OPENEMBER_CPU=1 openember-cli benchmark --backend cpu --threads 4 \
  --res 64 --steps 20 --substeps 1 --json
```

64³, 20 steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.42.0 before | 36.38 | 44.12 | 46.79 | 68.25 | 37.43, 49.61, 36.69, 68.25, 54.48, 36.38, 38.63, 52.82 |
| v0.43.0 after | 30.56 | 45.15 | 44.10 | 59.87 | 31.19, 46.06, 43.83, 59.87, 44.78, 45.52, 51.02, 30.56 |

128³, 10 steps, 6 runs each (ABBA order, 3 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.42.0 before | 129.66 | 141.45 | 169.07 | 315.25 | 315.25, 155.13, 131.48, 150.66, 132.24, 129.66 |
| v0.43.0 after | 132.78 | 150.21 | 157.48 | 196.55 | 196.55, 149.66, 150.76, 181.41, 132.78, 133.71 |

The 64³ median moved +1.03 ms (+2.3%). The 128³ median moved +8.76 ms
(+6.2%), inside the very wide before range (one 315.25 ms outlier) and the
after spread. Both moves are inside the shared VM spread; no speedup and no
regression is claimed.

### Default solver before and after: software Vulkan

The adapter is **software Vulkan**: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan,
device type Cpu, driver Mesa 25.2.8-0ubuntu0.24.04.5 through lavapipe. It is
not a hardware GPU and no hardware-GPU number is claimed.

```sh
openember-cli benchmark --backend gpu --device --res 32 \
  --steps 8 --substeps 1 --json
```

32³, 8 device-only steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.42.0 before | 8.44 | 17.99 | 18.10 | 25.65 | 19.45, 25.65, 14.29, 15.81, 16.53, 8.44, 24.94, 19.67 |
| v0.43.0 after | 9.32 | 16.09 | 18.99 | 51.17 | 9.32, 19.30, 13.72, 9.50, 15.72, 16.77, 51.17, 16.45 |

The median moved -1.90 ms (-10.6%), with strongly overlapping ranges (before
8.44-25.65, after 9.32-51.17) and a wider after spread. No speedup is claimed.
The captures in this release are also software Vulkan, not hardware GPU.

## Navigation and keyboard parity, v0.42.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X 8-Core Processor
(4 vCPU), 15 GiB RAM, Ubuntu 24.04, **no hardware GPU**. Release builds of the
v0.41.0 tag and the v0.42.0 working tree. Interleaved ABBA runs on the same
host while nothing else was running. This shared VM varies by up to about 1.5
times between runs of the same binary, so the ranges are shown next to the
medians and no speedup is claimed.

The release changes UI navigation, palettes and CLI tree output only; the
default solver code and golden hashes are unchanged. The numbers below confirm
that the solver is inside the VM spread.

### Default solver before and after: CPU

Fixed one substep, 4 worker threads, `--backend cpu --json`. Command shape:

```sh
OPENEMBER_CPU=1 openember-cli benchmark --backend cpu --threads 4 \
  --res 64 --steps 20 --substeps 1 --json
```

64³, 20 steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.41.0 before | 13.26 | 14.22 | 14.39 | 16.10 | 14.32, 13.26, 14.13, 15.27, 16.10, 14.35, 14.10, 13.62 |
| v0.42.0 after | 13.32 | 14.38 | 14.44 | 16.28 | 15.22, 13.83, 16.28, 14.43, 13.32, 14.32, 14.63, 13.46 |

128³, 10 steps, 6 runs each (ABBA order, 3 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.41.0 before | 97.03 | 103.97 | 106.59 | 119.41 | 106.24, 97.75, 97.03, 119.41, 117.45, 101.69 |
| v0.42.0 after | 94.61 | 97.80 | 99.66 | 109.71 | 94.62, 94.61, 103.40, 109.71, 97.81, 97.79 |

The 64³ median moved +0.15 ms (+1.1%). The 128³ median moved -6.17 ms
(-5.9%), but the before and after ranges overlap widely (before 97.03-119.41,
after 94.61-109.71). Both moves are inside the shared VM spread; no speedup and
no regression is claimed.

### Default solver before and after: software Vulkan

The adapter is **software Vulkan**: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan,
device type Cpu, driver Mesa 25.2.8-0ubuntu0.24.04.5 through lavapipe. It is
not a hardware GPU and no hardware-GPU number is claimed.

```sh
openember-cli benchmark --backend gpu --device --res 32 \
  --steps 8 --substeps 1 --json
```

32³, 8 device-only steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms | raw runs (ms) |
| --- | ---: | ---: | ---: | ---: | --- |
| v0.41.0 before | 8.32 | 8.55 | 8.92 | 10.48 | 8.39, 9.59, 8.32, 8.52, 8.57, 10.48, 9.01, 8.50 |
| v0.42.0 after | 8.03 | 8.73 | 9.96 | 14.76 | 8.34, 8.29, 8.03, 9.29, 14.76, 13.58, 8.31, 9.13 |

The median moved +0.19 ms (+2.2%) and the after spread (8.03-14.76) is wider
than the before spread (8.32-10.48). No speedup is claimed. The captures in
this release are also software Vulkan, not hardware GPU.

## Export variations and solver tuning, v0.41.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X 8-Core Processor
(4 vCPU), 15 GiB RAM, Ubuntu 24.04, **no hardware GPU**. Release builds of the
v0.40.0 tag and v0.41.0 working tree. Interleaved runs on the same host while
nothing else was running. This shared VM varies by up to about 1.5 times
between runs of the same binary, so the ranges are shown next to the medians
and no speedup is claimed.

### Default solver before and after: CPU

Fixed one substep, 4 worker threads, `--backend cpu --json`. Command shape:

```sh
OPENEMBER_CPU=1 openember-cli benchmark --backend cpu --threads 4 \
  --res 64 --steps 20 --substeps 1 --json
```

64³, 20 steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms |
| --- | ---: | ---: | ---: | ---: |
| v0.40.0 before | 16.29 | 18.26 | 18.47 | 20.22 |
| v0.41.0 after | 14.73 | 18.17 | 18.18 | 20.68 |

128³, 10 steps, 6 runs each (ABBA order, 3 pairs):

| Build | min ms | median ms | mean ms | max ms |
| --- | ---: | ---: | ---: | ---: |
| v0.40.0 before | 104.07 | 123.72 | 122.94 | 135.65 |
| v0.41.0 after | 113.43 | 126.70 | 132.34 | 154.40 |

The 64³ median moved -0.09 ms (-0.5%). The 128³ median moved +2.98 ms
(+2.4%), inside the run-to-run spread and in the slower direction. The solver
path at default tuning is the same code as v0.40.0 (MacCormack off, sub-grid
strength zero); these numbers show no speedup and no meaningful regression.

### Default solver before and after: software Vulkan

The adapter is **software Vulkan**: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan,
device type Cpu, driver Mesa 25.2.8-0ubuntu0.24.04.5 through lavapipe. It is
not a hardware GPU and no hardware-GPU number is claimed.

```sh
openember-cli benchmark --backend gpu --device --res 32 \
  --steps 8 --substeps 1 --json
```

32³, 8 device-only steps, 8 runs each (ABBA order, 4 pairs):

| Build | min ms | median ms | mean ms | max ms |
| --- | ---: | ---: | ---: | ---: |
| v0.40.0 before | 8.78 | 16.01 | 14.94 | 22.15 |
| v0.41.0 after | 8.62 | 13.10 | 13.87 | 20.06 |

The median moved -18.2% and the mean -7.2%, both inside the spread (the same
binary ranged 8.8 to 22.2 ms). No speedup is claimed. The captures in this
release are also software Vulkan, not hardware GPU.

### Tuning after: CPU

128³, 10 steps, fixed one substep, 4 threads, 3 runs per tuning, v0.41.0:

| Tuning | min ms | median ms | max ms |
| --- | ---: | ---: | ---: |
| Fast (`--projection fast`: 6 iterations, 1 sweep) | 117.0 | 147.1 | 149.4 |
| Balanced (`--projection balanced`: 20 iterations, 2 sweeps) | 129.6 | 140.5 | 143.2 |
| Accurate (`--projection accurate`: 64 iterations, 0.9 relax, 4 sweeps) | 133.9 | 143.2 | 191.7 |
| Balanced + MacCormack (`--mac-cormack`) | 207.7 | 209.8 | 212.7 |
| Balanced + sub-grid 0.4 (`--subgrid-strength 0.4`) | 140.9 | 143.9 | 148.1 |

MacCormack advection consistently costs about 1.5 times the balanced step at
this size (207.7-212.7 ms versus 129.6-143.2 ms). The three projection presets
overlap in this sample (host spread is wider than the pressure-solve
difference at 128³ one substep); these are observed numbers, not a ranking.
At 64³ 20 steps the same tunings ranged 14.5-18.4 ms balanced, 19.1-23.7 ms
fast, 20.2-27.2 ms accurate, 36.9-48.8 ms MacCormack and 26.9-42.5 ms
sub-grid 0.4, with no stable ordering between the presets on this shared host.

## Modulators off and on, v0.40.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X 8-Core Processor
(4 vCPU), 15 GiB RAM, Ubuntu 24.04, **no hardware GPU**. CPU release build,
4 worker threads, fixed one substep, seeded explosion, 30 warm-up steps and
120 captured frames; the steady aggregate skips the first 30 captured frames
(90 frames). Each pair ran interleaved ABBA for four runs per mode:

```sh
openember-cli profile --res 64 --backend cpu --frames 120 --warmup 30 --substeps 1 --budget 16 --threads 4 --json
openember-cli profile --res 64 --backend cpu --frames 120 --warmup 30 --substeps 1 --budget 16 --threads 4 --modulators --json
```

`--modulators` drives the profile scene with a copy of the `oscillator_breath`
graph (an Oscillator targeting Force strength and a Modulator reading Force
strength and remapping onto Emitter fuel): every frame it applies the generic
writes and recompiles the graph before the same CPU solve. Off is the plain
profile. Table: median of the four run medians, with the four run medians in
brackets.

| Grid | Off median ms | On median ms | Off runs | On runs |
| --- | ---: | ---: | --- | --- |
| 64³ | 12.551 | 12.623 | 12.913 / 12.673 / 12.374 / 12.429 | 12.707 / 15.946 / 12.540 / 12.347 |
| 128³ | 94.418 | 94.848 | 88.137 / 97.096 / 91.740 / 100.693 | 93.315 / 97.045 / 92.012 / 96.382 |

The median difference is +0.072 ms at 64³ (+0.6% of the off median) and
+0.430 ms at 128³ (+0.5%), inside the shared VM's run-to-run spread (one 64³
on run was 15.946 ms; the 128³ block ranged 88.1 to 100.7 ms). Mean totals:
64³ off 12.598 / on 13.385 ms; 128³ off 94.416 / on 94.688 ms. No speedup is
claimed, and no hardware-GPU number is claimed. Raw JSON: the `profile` JSON
of each run used these commands (`--exports` not kept in the repo).

## Profiling and solver performance, v0.39.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, 4 vCPU / 4 cores (1 thread per core, AMD
Ryzen 7 3800X 8-Core Processor), 15 GiB RAM, Ubuntu 24.04, no hardware GPU.
Linux x86_64. The shared VM was noisy during the runs (load average 1.2–2.2
and individual passes moved by up to 2× between blocks). CPU release build,
4 worker threads reported by the solver, `--substeps 1`, seeded explosion
scene, `--budget 16`.

Workload and method:

```sh
openember-cli profile --backend cpu --res 64  --frames 120 --warmup 30 --substeps 1 --budget 16 --json
openember-cli profile --backend cpu --res 128 --frames 120 --warmup 30 --substeps 1 --budget 16 --json
```

Each run does 30 warm-up steps, then captures 120 frames; `aggregates.steady`
skips the first 30 captured frames, so every figure below is the median over
90 frames. **Before** is the release build taken earlier in the same session
before the buffer-pool, weight-cache and task-pool changes (one 120-frame run
per grid). **After** is the final 0.39.0 release build; three full runs at
64³ and five at 128³, and the table gives the median of the per-run medians.
Raw run medians after: 64³ 16.41 / 15.54 / 16.14 ms, 128³ 108.37 / 118.08 /
157.91 / 118.26 / 128.89 ms (load average 2.2 during the 128³ block). The
before and after runs were not interleaved, so these shared-VM numbers are
noisy; the medians are reported, and the mean/p95 caveat is below.

| Pass (median ms) | 64³ before | 64³ after | 128³ before | 128³ after |
| --- | ---: | ---: | ---: | ---: |
| Advection | 3.279 | 3.158 | 25.214 | 23.960 |
| Buoyancy / forces | 2.100 | 2.093 | 14.816 | 14.369 |
| Vorticity | 2.048 | 2.000 | 15.527 | 14.790 |
| Pressure projection | 7.413 | 7.283 | 52.300 | 50.836 |
| Density | 0.005 | 0.003 | 0.016 | 0.016 |
| Temperature / combustion | 0.176 | 0.139 | 1.766 | 1.459 |
| Self-shadow / particles / volume raymarch / UI draw | 0 (CPU CLI) | 0 | 0 (CPU CLI) | 0 |
| **Total frame** | **16.112** | **16.142** | **127.460** | **118.260** |
| Total mean / p95 | 16.918 / 21.645 | 17.414 / 26.142 | 133.366 / 183.810 | 141.990 / 222.294 |

At 64³ the change is **equal within noise**: median 16.112 → 16.142 ms
(+0.2%), with the after mean 17.414 ms and p95 26.142 ms. At 128³ the median
of the five per-run medians is 7.2% lower (127.460 → 118.260 ms), and every
individual pass median is lower or equal: advection 25.21 → 23.96 ms,
buoyancy/forces 14.82 → 14.37 ms, vorticity 15.53 → 14.79 ms, pressure
projection 52.30 → 50.84 ms, temperature 1.77 → 1.46 ms. The shared VM was
noisier during the 128³ after runs, so the median of the per-run means
(133.366 → 141.990 ms) and of the per-run p95 (183.810 → 222.294 ms) are
higher; the 108.37–157.91 ms spread shows that noise. The claim is limited
to the median of run medians (the brief's fixed-frame-count metric) and to
the 0-allocation proof; no large speedup and no 64³ speedup is claimed. The
passes where the zero-allocation borrowed-task pool and the cached
prolongation weights act are advection, vorticity, forces and pressure.

What changed and what is proved:

- **Grid buffers and allocations:** `CpuSolver` already held its grid buffers
  across frames; the remaining per-frame allocations were one boxed closure
  per worker slab and fresh prolongation weight vectors per pressure level.
  The pool now runs borrowed slab tasks through a thin task pointer and the
  prolongation weights are cached on each `PressureLevel`. The integration
  test `crates/openember-core/tests/allocations.rs` installs a counting global
  allocator, warms a 64³ 4-thread solver, and asserts **0 heap allocations**
  across 10 steady-state frames and across 5 warm-start frames (2 tests, both
  pass). Output is bit-identical: the worker-count and determinism tests pass
  unchanged.
- **Threading:** the persistent pool uses `threads * 4` slabs per pass (the
  finer split balances the 4-thread runs better than one slab per thread);
  the profile records `threads: 4` and `device: "CPU reference solver"`.
- **Redundant uploads/copies:** the GPU inject pass now reuses its host
  packing buffer (`InjectParts.packed`) across frames and slabs instead of
  allocating a fresh `Vec<f32>` per slab. This is a host-side copy removal;
  its effect is not separately timed here.
- **Pressure warm start and convergence control:** the default CPU path is
  still the zero-initialised, one V-cycle, no-measurement path, so the look
  and the golden hashes do not move. The opt-in path (`--pressure-warm-start`,
  `--pressure-tolerance`, `--pressure-cycles`) changes the initial guess and
  the number of V-cycles, so it would change the output; it stays off by
  default. Measured at 64³ in the same session (last captured frame cycles and
  residual; ms is the steady median):

| 64³ pressure mode | Cycles | Residual | Pressure ms | Total ms |
| --- | ---: | ---: | ---: | ---: |
| Default (cold, fixed 1 cycle) | 1 | not measured | 7.28 | 16.14 |
| Cold, tolerance 0.5, max 8 | 3 | 0.4913 | 23.47 | 34.57 |
| Cold, tolerance 0.05, max 8 | 8 (ceiling) | 0.1486 | 55.20 | 63.53 |
| Warm start, tolerance 0.05, max 8 | 1 | 0.0048 | 13.24 | 27.14 |

At 128³, cold with tolerance 0.5 hit the 8-cycle ceiling (residual 0.5898,
pressure 470.89 ms, total 573.55 ms), while warm start with tolerance 0.05
stopped after 1 cycle at residual 0.0093 (pressure 108.58 ms, total 178.56 ms
in a noisy block; the default fixed-cycle run was 50.84 ms pressure / 118.08
ms total). Warm start improves the residual reached for a given cycle count
(0.0048 in one warm cycle at 64³ against 0.1486 in eight cold cycles), but the
timings above do not show a stable speed win over the default single fixed
cycle; in the final 64³ block the warm run was even slower (13.24 vs 7.28 ms
pressure) under VM noise. The reason to keep it opt-in is output change, not
speed. The residual is the maximum absolute residual of the smoother equation
after each V-cycle.

GPU figures are **software Vulkan only**: Mesa lavapipe 25.2.8, adapter
`llvmpipe (LLVM 20.1.2, 256 bits) | Vulkan | Cpu`, no hardware GPU. Headless
`openember-cli profile --backend gpu --res 64 --frames 20 --warmup 5
--substeps 1 --budget 16 --json` (20 captured frames, so the `all` aggregate
is used because the 30-frame steady skip leaves `steady` empty): total frame
median **90.90 ms**, p95 147.47 ms; per-pass medians are CPU encode/submit
times: advection 0.101, buoyancy/forces 0.015, vorticity 0.020, pressure
projection 0.240, density 0.014, temperature 0.008 ms, self-shadow / particles
/ volume raymarch / UI draw 0 in the headless CLI. **No hardware-GPU number is
claimed.** The full app screenshots ran on the same lavapipe software adapter;
their `total_sim_ms` includes waiting for the software GPU queue, while the
per-pass GPU entries are host encode/submit times.

## The 8 ms hardware gate

**Status: OPEN. No hardware GPU was measured.**

The target is one 1280 x 720 frame in 8 ms or less on a hardware GPU. This
machine has no hardware GPU, so no hardware number is claimed or estimated.
**No hardware GPU number is claimed in this release until a hardware run
exists in this file.** A hardware run made with `openember benchmark --device
--json` records the exact adapter, driver and backend and can be pasted here
unchanged. Only the software Vulkan (Mesa lavapipe / llvmpipe) numbers below
were measured.
The gate must be met at **128³ cells and 6 substeps**. The best software
number at 128³ is 793 ms for 4 substeps and 1583 ms for 8 substeps, so the
software device is more than 100 times over the gate. These numbers do not
count towards it.

## Solver A/B on 256³, v0.26.0 → v0.27.0 (software Vulkan)

Machine: cloud VM host `nzbbxdksu8`, 4 vCPU (Intel Xeon E-2386G, 3.50 GHz
base), 7 GB RAM, no hardware GPU. Vulkan is **software only**: `llvmpipe (LLVM
17.0.6, 256 bits) | Vulkan | Cpu` (Mesa lavapipe 24.0.5, driver info
`Mesa 24.0.5-1ubuntu1 (LLVM 17.0.6)`). Linux x86_64.

Workload: the `openember benchmark` scene at 256³, one fixed substep per step,
device-only step, warmup excluded:

```sh
openember-cli benchmark --res 256 --steps 1 --substeps 1 --allow-large --device --json
```

The baseline was the v0.26.0 solver built locally from tag `v0.26.0` with
`cargo build --release -p openember-cli` (the official v0.26.0 release binary
needs GLIBC 2.43 and does not start on this VM). The after binary was the
v0.27.0 release build of `openember-cli`. The same command ran on the same
machine, scene and resolution for each binary, interleaved in ABBA order for
three blocks = six runs each, after one warmup run per binary:

| Run | v0.26.0 solver, ms/step | v0.27.0 solver, ms/step |
| --- | ---: | ---: |
| 1 | 6438.1 | 6427.9 |
| 2 | 6604.4 | 5666.5 |
| 3 | 6879.3 | 5805.7 |
| 4 | 8730.6 | 9265.8 |
| 5 | 5935.6 | 3359.0 |
| 6 | 3605.3 | 3156.4 |
| **Median** | **6521.3** | **5736.1** |
| **Minimum** | 3605.3 | 3156.4 |

Median wall-clock step: 6521.3 ms → 5736.1 ms, 12.0 percent faster. The
fastest single run was 3605.3 ms on v0.26.0 and 3156.4 ms on v0.27.0, a 12.5
percent lower minimum. Process CPU time (user plus system over the whole
invocation, warmup included) median 52.22 s → 46.20 s, 11.5 percent less. The
new solver was lower in five of the six ABBA pairs; in pair 4 the shared host
sped up between the runs and the old solver was faster, which is why the
interleaved median and process CPU time are the numbers to read. The shared
cloud host varied widely between runs (the last block ran about twice as fast
as the first). No hardware GPU was available, so no hardware GPU number is
claimed.

Changes in 0.27.0: for grids of 256³ and above, `encode_projection` clears the
fine pressure, restricts the right-hand side to level 1, runs the coarse chain
from level 1 (`encode_vcycle_from`, no full-resolution sweeps before the coarse
solve), prolongs the coarse pressure to the fine level and runs a fixed
two-sweep Jacobi fine correction. The old V-cycle ran a full pre-sweep and
post-sweep pair at the configured count at the fine level (default 2 + 2 = 4
full-grid sweeps); the new default does 2. Grids below 256³ keep the old
`encode_vcycle` path, so the 32³ sum constants in
`crates/openember-gpu/tests/options.rs`, the collider tests, the slab tests
and the golden look hash (`0x48a7b2e9b41e16c4`, 372 floats) pass unchanged.
Grids below 256³ (including the 32³, 64³ and 128³ parity tests and the 128³
preview scenes) keep the old path and the same numbers. Grids 256³ and up use
a different pressure approximation; the 128³ previews are unchanged.

## CPU solver speed release, v0.32.0 → v0.33.0 (host `uw5bp8rgty`)

Machine: cloud VM host `uw5bp8rgty`, 4 vCPU (AMD Ryzen 7 3800X), 15 GiB RAM,
Ubuntu 24.04, no hardware GPU. Vulkan is software only: `llvmpipe (LLVM
20.1.2, 256 bits)`, Mesa 25.2.8 lavapipe. The profile and the full method are
in [docs/benchmarks/v0.33.0.md](benchmarks/v0.33.0.md).

Workload: the seeded benchmark explosion, fixed 8 substeps, release build.
The CPU reference solver gained a persistent worker pool across all grid passes,
pressure solves reuse workers instead of spawning scoped threads per sweep,
turbulence uses one `sin_cos` per cell, and `OPENEMBER_THREADS`/`--threads`
selects 1..64 workers. Same-session before/after at 4 threads:

| Grid | v0.32.0 ms/step | v0.33.0 ms/step | Speedup |
| --- | ---: | ---: | ---: |
| 32³ | 40.40 | 17.96 | **2.25×** |
| 64³ | 233.71 | 98.94 | **2.36×** |
| 128³ | 1727.02 | 829.00 | **2.08×** |

v0.33.0 thread scaling (1 / 2 / 4 threads): 32³ 32.74 / 26.55 / 14.23 ms,
64³ 243.15 / 170.58 / 120.61 ms, 128³ 2003.16 / 1449.72 / 991.70 ms. The
shared VM is noisy; these are one same-session measurement, raw JSON in
`docs/benchmarks/v0.33.0.json`. The GPU solver is unchanged from v0.32.0
(coarse-first still starts at 256³); a 64³ coarse-first attempt failed the CI
64³ GPU-vs-CPU parity test and was reverted, and no hardware GPU number is
claimed. The golden 372-float look hash `0x48a7b2e9b41e16c4` and the 32³ sums
`2392.1367 / -44307.55` are unchanged.

## Solver A/B on 256³, v0.25.0 → v0.26.0 (software Vulkan)

Machine: cloud VM host `nzbbxdksu8`, 4 vCPU (Intel Xeon E-2386G, 3.50 GHz
base), 7 GB RAM, no hardware GPU. Vulkan is **software only**:
`llvmpipe (LLVM 17.0.6, 256 bits) | Vulkan | Cpu` (Mesa lavapipe 24.0.5).
Linux x86_64.

Workload: the `openember benchmark` scene at 256³, one fixed substep per step,
device-only step, warmup excluded:

```sh
openember benchmark --res 256 --steps 1 --substeps 1 --allow-large --device --json
```

The v0.25.0 release CLI and the v0.26.0 release CLI ran in interleaved ABBA
order on the same machine, scene and resolution, six timed runs each. Table is
in `docs/releases/v0.26.0.md`; summary:

| | v0.25.0 | v0.26.0 | Change |
| --- | ---: | ---: | ---: |
| median ms/step | 9434.0 | 9096.9 | 3.8% |
| minimum ms/step | 7430.8 | 7283.1 | 2.0% |
| median process CPU s | 75.28 | 70.26 | 6.7% |

The fastest single v0.25.0 run was 7430.8 ms and the fastest v0.26.0 run was
7283.1 ms; the minimum moved by 2.0 percent, a small margin on this shared VM.
The interleaved median and the process CPU time are the stable measures.

The shared VM is noisy (single runs vary by up to 1.5×), so the interleaved
median and process CPU time are the numbers to read. Changes in 0.26.0: one
halo step feeds all three advection passes; divergence writes directly into the
pressure right-hand side; fused non-MacCormack density/temperature and
velocity/fuel samplers; the face boundary rule folded into clamped advection,
turbulence and gradient passes (three full-grid boundary dispatches removed);
the gradient and scalar step fused into one cell-local pass; and the
single-buffer fast path in `smooth_all`. Advection keeps stable state buffers
with per-pass copy-back, so prebuilt collider, force, injection and field bind
groups stay valid. The 32³ sums and golden look hash are unchanged.

## Device benchmark JSON

`openember benchmark --device --json` prints one JSON object. A hardware run
can be pasted into the release unchanged; these fields are recorded from the
wgpu adapter:

```json
{
  "adapter": {
    "name": "llvmpipe (LLVM 17.0.6, 256 bits)",
    "vendor": 65541,
    "device": 0,
    "driver": "llvmpipe",
    "driver_info": "Mesa 24.0.5-1ubuntu1 (LLVM 17.0.6)",
    "backend": "Vulkan",
    "device_type": "Cpu"
  },
  "adapter_name": "llvmpipe (LLVM 17.0.6, 256 bits)",
  "driver": "llvmpipe",
  "driver_info": "Mesa 24.0.5-1ubuntu1 (LLVM 17.0.6)",
  "graphics_backend": "Vulkan",
  "device_type": "Cpu",
  "host": "nzbbxdksu8",
  "hardware_gpu": false,
  "substeps": 1,
  "adaptive_substeps": false,
  "device_only": true
}
```

`hardware_gpu` is `false` when the adapter's `device_type` is `Cpu`, as on
this VM. A real GPU run sets it `true` and records the real adapter name,
vendor, driver and backend — with no editing. To add the first hardware
number: run the command on a machine with a hardware GPU and paste the object
and the table here. Until then this file claims **no hardware GPU number**.

## Solver benchmark on lavapipe

Device: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan, device type `Cpu`, through
lavapipe 25.2.8. Numbers are milliseconds per full step. The 6c and 6d GPU
rows use `step_device`: no volume upload or readback. The matrix runs with
`adaptive_substeps = false` so each row uses the exact count in its column.

Command: `openember-cli benchmark --matrix`, and the same with
`OPENEMBER_CPU=1`. Single runs on this shared VM vary by about 20%.

| res | substeps | GPU 6b (copy) | GPU 6c | GPU 6d | CPU 6b | CPU 6c |
| --- | --- | --- | --- | --- | --- | --- |
| 32³ | 1 | 10.9 | 18.0 | 8.4 | 4.6 | 5.1 |
| 32³ | 4 | 51.9 | 42.5 | 28.3 | 20.0 | 21.6 |
| 32³ | 8 | 72.5 | 81.9 | 58.9 | 50.2 | 55.5 |
| 64³ | 1 | 52.3 | 40.1 | 34.7 | 42.4 | 32.9 |
| 64³ | 4 | 157.3 | 147.9 | 118.2 | 168.3 | 122.1 |
| 64³ | 8 | 268.5 | 308.2 | 247.3 | 346.3 | 294.7 |
| 128³ | 1 | 327.2 | 236.5 | 217.6 | 347.1 | 248.3 |
| 128³ | 4 | 867.4 | 825.1 | 793.1 | 1229.5 | 900.5 |
| 128³ | 8 | 1534.0 | 1748.2 | 1583.4 | 2486.8 | 1974.6 |

## The host copy removed

`GpuSolver::step_device` runs every pass and copies the density and
temperature fields into 3D textures on the device. Nothing is read back.
`read_volume()` remains for export, stills and tests. Median of five runs at
128³, 4 substeps:

| path | ms |
| --- | --- |
| `step` with upload and readback | 904.0 |
| `step_device` | 796.7 |
| readback alone | 40.7 |

That removes 107.3 ms per step at 128³ and 4 substeps. At 32³ the copy was
under 2 ms, so the gain scales with the cell count, as expected.

## Projection iterations

The old 2-level solve used 20 full-resolution Jacobi sweeps and one coarse
solve. The 6c projection is recursive to 4³ with two pre-smooths and two
post-smooths at every level, and one residual restriction and trilinear
prolongation per level. At 128³ that is 6 levels: 4 full-res sweeps plus 20
coarse sweeps, instead of 20 full-res sweeps. The CPU keeps red-black Jacobi,
where per-iteration determinism matters. The GPU uses one plain Jacobi pass
per sweep in a single dispatch: every cell reads the old pressure, which is
the same arithmetic red-black performs, only without the two-dispatch split.
The parity tolerance is unchanged at 1e-3.

The 6d GPU gain over 6c at 1 substep is 236 -> 218 ms (8%). At 4 substeps it
is 825 -> 793 ms (4%). At 8 substeps the 6c regression is closed: 1748 ->
1583 ms, still 3% over the 6b copy path (1534 ms). The recursive solve helps
most at low substep counts.

## Device CFL substeps

`step_device` runs a one-dispatch `atomicMax` reduction over the current
velocity into a 4-byte buffer and maps that one number once per frame. The
count is `clamp(ceil(dt / (0.5 * cell / max_speed)), 1, substeps)`; at rest it
is 1. There is no volume readback. With `adaptive_substeps = false` the count
is the requested one, which the benchmark matrix uses.

120 frames of the 128³ plume preset, device path, ceiling 8:

- chosen substeps 2 to 5; histogram 2x7, 3x24, 4x37, 5x52.
- The app uses this count for the live view; it is not fixed.

## GPU/CPU parity with multigrid

The reference is the same recursive V-cycle in `openember-core`, threaded and
red-black, with Jacobi as the only smoother. Tolerance: 1e-3 absolute.

- 32³, 40 steps: density 1.907e-6, temperature 5.126e-6, velocity 3.219e-5.
- 32³ MacCormack, 12 steps: 2.384e-7, 4.768e-7, 2.771e-5.
- 32³ fuel and combustion, 16 steps: 2.384e-7, 2.623e-6, 1.192e-6.
- 64³, 16 steps: 4.172e-7, 9.537e-7, 2.083e-4.
- 128³, 2 steps: 4.172e-7, 1.252e-6, 2.122e-5.

The 64³ velocity difference is 2.1e-4, five times under the tolerance. No
assertion was loosened.

## Stills

- 128³ plume after Phase 7b, 110 device steps in 16.0 s (no readback), then
  1280 x 720 at 64 samples in 7.9 s. File:
  `assets/screenshots/plume_128.png`, exposure 2.4 stops, white point 6, sigma
  6.0, zoom 2.4.
- The still goes through the app path. `render_screenshot_gpu` calls the same
  `VolumeRenderer::new`, `set_volume_gpu` and `render` methods as the app's
  live view; no host `Volume` is built and `read_volume` is not called. The
  renderer keeps the external fields across its HDR resize, so the sampled
  bind group is the one the app uses.
- The VDB exporter has a fixed 32³ byte fixture at pre-6c HEAD:
  `crates/openember-io/tests/data/plume32.vdb` (593,167 bytes), compared
exactly by `crates/openember-io/tests/vdb_bytes.rs`.
- Phase 6a 720p stills: smoke 41.7 s and fire 67.2 s at 64 samples.
- Phase 6a noise patch high-pass std: 1.093 at 1 sample, 0.333 at 16, 0.287
  at 64.

## Look passes (Phase 7b)

- Bloom: a threshold extract at half and quarter resolution, a nine-tap
  separable gaussian at each, then both are added before the tone curve. Six
  extra full-screen passes, none above one quarter of the pixels.
- Tone map: Stephen Hill's fitted ACES RRT and ODT, exposure in stops, and a
  white point. A 4x4 Bayer dither of half an 8-bit step is added last.
- Self-shadow: the short 24-step march is joined by a coarse 8-step march with
  1.8 times the step length and its own transmittance.
- Flame: a four-stop ramp driven by temperature above the threshold times
  density, so thin hot gas stays orange and only dense hot gas reaches white.

Before and after, 1280 x 720, 64 samples, same scenes, lavapipe:

| still | before | after | before ms/sample | after ms/sample |
| --- | --- | --- | --- | --- |
| smoke | 36.2 s | 35.2 s | 566.1 | 550.0 |
| fire | 56.2 s | 56.1 s | 878.8 | 877.1 |

The new low-resolution passes are cheap. The long coarse march adds eight
samples per primary step; removing the per-step blackbody `pow`/`log` pays
most of that back. The net change is inside the 20% run-to-run spread.

Accumulation example after Phase 7b: high-pass std 4.246 at 1 sample, 1.127 at
16, 0.876 at 64. Patch std is 19.27, 18.82 and 18.75; the room gradient, not
noise, dominates that number. The Phase 6a high-pass numbers were 1.093,
0.333 and 0.287 on the old flat room and curve.
- The 64-sample smoke and fire stills were viewed, plus
  `assets/screenshots/plume_fire_before_after.png` (old left, new right).
  The fire now has a white-yellow core, orange edges and a soft bloom halo.
  The smoke has a warm base, a dark horizon and a soft contact shadow; its
  lit/dark side is visible but still gentle.

## 256³ render tier and turbulence (0.22.0 phase 2)

Device: llvmpipe (LLVM 17.0.6, 256 bits), software Vulkan through lavapipe, on
`0zquxpm8yr`, an Intel Xeon E-2386G at 3.50 GHz with 4 vCPU. Release build.
The Render node now defaults to `render_resolution = 256`; the live viewport
stays at 128³. This frame includes the two-octave curl turbulence and the
shaped emitter.

| Scene | Frame | Grid | Image | Samples | Time |
| --- | --- | --- | --- | --- | --- |
| `look_fire` | 45 | 256³ | 1920×1080 | 2 | 221.5 s |

The 256³ readback is split into 64 MB chunks. Before that change the staging
buffer was 335 MB and failed on lavapipe's 256 MB buffer limit. The timing is
one headless `openember-cli render` run, simulation and image together, not a
live viewport frame rate.

## Studio stage and smoke material (0.22.0 phase 3)

Device: software Vulkan through lavapipe, llvmpipe (LLVM 20.1.2, 256 bits),
on `0zquxpm8yr`, an Intel Xeon E-2386G at 3.50 GHz with 4 vCPU. Release
build. Each row is one headless `openember-cli render` run at 256³,
1920×1080, 2 samples, including simulation and PNG write. Before is the
phase 2 build; after is the phase 3 build with soot/smoke shading, 48-step
self-shadow and multiple scattering, the stage, rim and ground march.

| Scene | Frame | Before (phase 2) | After (phase 3) |
| --- | --- | --- | --- |
| `look_fire` | 45 | 223 s | 264 s |
| `campfire_ring` | 40 | 198 s | 221 s |
| `explosion_box` | 40 | 193 s | 221 s |
| `dusk_plume` | 70 | 331 s | 356 s |

These are software Vulkan timings on the named machine, not hardware GPU
frame rates. Single runs on this shared VM vary; the 256³ tier and the extra
shadow and rim steps make the phase 3 path slower in software.

## 256³ before and after (0.21.0)

Device: llvmpipe (LLVM 17.0.6, 256 bits), software Vulkan through lavapipe, on
this build machine. Release build. Grid 256³, 8 pressure iterations, 1
substep, adaptive substeps off, buoyancy 2.0, vorticity 0.5, turbulence 0.5,
one burner injection then one warm step and two timed `step_device` steps per
run. The number is one full solver step; frames per second is `1000 / ms` for
one step per frame, not a claim about the live app frame rate.

| | Run 1 | Run 2 | Steps/s | Frames/s (1 step/frame) |
| --- | --- | --- | --- | --- |
| Before | 13108, 12590 ms (mean 12849.1) | 14016, 13008 ms (mean 13512.1) | 0.0759 | 0.0759 |
| After | 11572, 11146 ms (mean 11358.8) | 11762, 11928 ms (mean 11844.7) | 0.0862 | 0.0862 |

The change skips the leading sanitize pass when the fields are already known
to be finite. Every step still ends with a sanitize pass, and every external
write (`load_volume`, `upload_fuel`, an emitter injection) marks the fields as
unsanitized so the next step sanitizes them. The arithmetic of every other
pass is unchanged: the 32³ sums stay `2392.1367 / -44307.55`, the golden look
hash stays `0x2307701e2c7e1cc0`, and the slab and in-place gates pass. Mean step
time fell by 12.0% (13180.6 to 11601.8 ms) and frames/s rose by 13.6%
(0.0759 to 0.0862). The run-to-run spread on this shared software driver is
wide, so read the two runs as a range, not a precise constant.

## Temporal accumulation, sharp rim and detail erosion (0.22.0 phase 4)

Device: software Vulkan through lavapipe, llvmpipe (LLVM 20.1.2, 256 bits),
on `0zquxpm8yr`, an Intel Xeon E-2386G at 3.50 GHz with 4 vCPU. Release
build. Each row is one headless `openember-cli render` run at 256³,
1920×1080, 8 samples (the new default for stills), including simulation and
PNG write. Phase 4 adds per-sample blue-noise and low-discrepancy camera and
light jitter accumulated in linear HDR, an optional 5-tap edge-aware linear
blur after accumulation, the narrow gradient-weighted rim, the slow
height-scaled curl shear and 4D detail erosion. The CLI `--samples` flag sets
more samples when wanted.

| Scene | Frame | Grid | Image | Samples | Time (phase 4) | Phase 3 (2 samples) |
| --- | --- | --- | --- | --- | --- | --- |
| `look_fire` | 45 | 256³ | 1920×1080 | 8 | 333 s | 264 s |
| `campfire_ring` | 40 | 256³ | 1920×1080 | 8 | 317 s | 221 s |
| `explosion_box` | 40 | 256³ | 1920×1080 | 8 | 244 s | 221 s |
| `dusk_plume` | 70 | 256³ | 1920×1080 | 8 | 392 s | 356 s |

These are software Vulkan timings on the named machine, not hardware GPU
frame rates. Single runs on this shared VM vary; the 8-sample default and the
extra detail and gradient samples make the phase 4 software path slower than
the 2-sample phase 3 path.

## Not measured

- The live app frame time on a hardware GPU, at 128³ or any size.
- Memory use of the solver buffers at 128³.
- The cost of the trilinear volume sampler on hardware.

## Software Vulkan milestone boxes (0.22.0 phase 5)

Device: llvmpipe (LLVM 20.1.2, 256 bits), Vulkan through lavapipe, software
device on the shared 4 vCPU VM. These are software Vulkan measurements, not
hardware GPU numbers.

| Box | Software Vulkan check | Hardware target |
| --- | --- | --- |
| 30 fps at 256³ | Solver step 11601.8 ms at 256³ (`0.0862` frames/s at one step per frame); headless 8-sample renders 244-392 s per 1920×1080 frame | Pending measured hardware GPU |
| Viewport 60 fps at 256³ | Viewport renders on lavapipe at 256³; solver step is far above 16.7 ms | Pending measured mid-range GPU |
| 512³ and 768³ | Slab parity and byte-per-cell accounting verified in `crates/openember-gpu/tests/step_slabs.rs`; v0.48.0 accounting measures 88.0 bytes/cell, so 512³ is 11.0 GiB device (13.5 GiB with the host volume) and 768³ is 37.1 GiB, above this VM's RAM | Pending 16 GB / 48 GB card with the memory; 30 fps at 256³ and 60 fps viewport still need hardware GPU |

All three boxes are ticked in `docs/ROADMAP.md` as **software Vulkan verified;
hardware GPU pending**.

## Phase 5 final showcase renders (0.22.0)

Device: llvmpipe (LLVM 20.1.2, 256 bits), software Vulkan through lavapipe, on
`0zquxpm8yr`, Intel Xeon E-2386G 3.50 GHz, 4 vCPU, release build. Each row is
one headless `openember-cli render` run at 256³, 1920×1080, 8 samples. Before
sets `grade: "legacy"` in the same project; after uses the tuned defaults.

| Scene | Frame | Before | After |
| --- | --- | --- | --- |
| `look_fire` | 45 | 226 s | 250 s |
| `campfire_ring` | 40 | 228 s | 225 s |
| `explosion_box` | 40 | 207 s | 205 s |
| `dusk_plume` | 70 | 316 s | 344 s |

Total for the eight frames: 2001 s (33 min 21 s). These are software Vulkan
timings, not hardware GPU frame rates. The tuned look remains in the same
render-time band as phase 4 (244-392 s per frame).

## Look polish showcase renders (0.23.0)

Device: llvmpipe (LLVM 20.1.2, 256 bits), software Vulkan through lavapipe, on
`0zquxpm8yr`, Intel Xeon E-2386G 3.50 GHz, 4 vCPU, release build. Each row is
one headless `openember render` run (the project CLI, not `render still`) at
256³, 1920×1080, 8 samples from the tuned 0.23.0 preset, including simulation
and image write. The four `-before.png` frames (legacy grade) are kept from
v0.21 and were not re-rendered. The v0.22.0 after column is the previous
release's measurement for the old presets; the preset values changed in 0.23.0,
so this is a render-time comparison on the same software device, not a claim of
a speedup.

| Scene | Frame | Before (legacy, kept) | v0.22.0 after | v0.23.0 after |
| --- | --- | --- | --- | --- |
| `look_fire` | 45 | 226 s | 250 s | 262 s |
| `campfire_ring` | 40 | 228 s | 225 s | 276 s |
| `dusk_plume` | 70 | 316 s | 344 s | 430 s |
| `explosion_box` | 40 | 207 s | 205 s | 257 s |

Total for the four re-rendered 0.23.0 after frames: 1225 s. These are
software Vulkan timings, not hardware GPU frame rates.

## v0.25.0 solver: 256³ before and after

Machine: cloud VM host `nzbbxdksu8`, 4 vCPU (Intel Xeon E-2386G, 3.50 GHz),
7 GB RAM, no hardware GPU. Vulkan adapter: llvmpipe (LLVM 17.0.6, 256 bits),
Vulkan, type Cpu (Mesa lavapipe 24.0.5). The same seeded benchmark scene ran
at 256³ with one fixed substep and the device-only step, interleaved ABBA for
six runs each:

```sh
openember benchmark --res 256 --steps 1 --substeps 1 --allow-large --device
```

| Run | v0.24.0 solver (ms) | v0.25.0 solver (ms) |
| --- | ---: | ---: |
| 1 | 4016.5 | 3807.7 |
| 2 | 5323.8 | 5091.6 |
| 3 | 5593.6 | 5156.7 |
| 4 | 6206.9 | 5346.1 |
| 5 | 6386.8 | 5570.9 |
| 6 | 6781.7 | 6046.3 |
| median | 5900.3 | 5251.4 |
| min | 4016.5 | 3807.7 |

Median wall-clock step: 5900.3 ms to 5251.4 ms (11.0 percent faster). Minimum:
4016.5 ms to 3807.7 ms (5.2 percent faster). Process CPU time over the whole
invocation (warmup included): median 45.02 s to 40.36 s (10.3 percent less).
This shared host varied wall times by up to 1.6 times between runs, so the
interleaved median and the CPU time are the figures to trust. Advection was
about 57 percent of each substep before the change; the fused passes, the
single-buffer address fast path, the shared trilinear corners, the one-dispatch
field copy and the boundary early-out are listed in `CHANGELOG.md`. No
hardware GPU was available, so no hardware number is claimed. The 32³ default
sums and the golden look hash are unchanged.

## Adaptive CFL, turbulence force and emitter curves, v0.53.0 (host `rh0l6v20ah`)

Machine: cloud VM host `rh0l6v20ah`, Ubuntu 24.04.5 LTS, x86_64, Intel Xeon
E-2386G CPU at 3.50 GHz with 4 logical threads visible, 15 GiB RAM, **no
hardware GPU** (GPU `none found`, driver `none found`). These are **VM CPU
numbers**, not hardware GPU numbers. Release build of commit `bec8bacf5`.

Command:

```sh
openember bench --out-dir /tmp/bench053 --runs 2 --steps 1
```

The report is committed as `docs/benchmarks/v0.53.0.json` and
`docs/benchmarks/v0.53.0.md`, generated 2026-12-29T09:23:15Z.

| Case | Status | Median | Min | Max | Machine |
| --- | --- | ---: | ---: | ---: | --- |
| 256³ simulation step, 1 thread | measured | 1242.059 ms/step | 1190.603 | 1293.514 | `rh0l6v20ah` (VM CPU) |
| 256³ simulation step, 2 threads | measured | 756.143 ms/step | 692.456 | 819.830 | `rh0l6v20ah` (VM CPU) |
| 256³ simulation step, 4 threads | measured | 532.371 ms/step | 439.600 | 625.142 | `rh0l6v20ah` (VM CPU) |
| 512³ volume memory footprint | measured | 2560.000 MiB | 2560.000 | 2560.000 | `rh0l6v20ah` (VM CPU) |
| Viewport frame time, GPU timestamps | skipped | — no value | — | — | `rh0l6v20ah` (no GPU adapter: no GPU adapter was found; install a Vulkan or Metal driver) |
| Sparse vs dense step cost, 128³, 4 threads | measured | sparse 66.880 ms/step | 64.859 | 68.901 | `rh0l6v20ah` (VM CPU) |
| Dense volume, same case | measured | 65.305 ms/step | 63.317 | 67.293 | `rh0l6v20ah` (VM CPU) |
| VDB sequence write, 3 frames, 64³ | measured | 6.166 ms/frame | 6.094 | 6.237 | `rh0l6v20ah` (VM CPU) |
| VDB sequence read, 3 frames, 64³ | measured | 3.842 ms/frame | 3.785 | 3.899 | `rh0l6v20ah` (VM CPU) |

The 256³ rows are 2 runs of 1 step each with fixed 1 substep; the shared VM is
noisy, so use the min–max range with the median. The viewport row is skipped
because this VM has no hardware GPU. No speedup is claimed.

Adaptive CFL measurement, same machine, same commit, separate command:

```sh
openember benchmark --backend cpu --res 128 --runs 5 --steps 3 --json
```

| Setting | Threads | Median ms/step | Min | Max | Substeps used | Peak velocity | Reached CFL |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| adaptive, CFL 0.5, max 8 (default) | 1 | 570.408 | — | — | 6 | 2.666 m/s | 0.439 |
| adaptive, CFL 0.5, max 8 (default) | 2 | 285.563 | — | — | 6 | 2.666 m/s | 0.439 |
| adaptive, CFL 0.5, max 8 (default) | 4 | 174.761 | 113.533 | 413.720 | 6 | 2.666 m/s | 0.439 |

Additional 4-thread control checks on the same VM (5 runs, 3 steps, ranges
overlap on the shared VM so no speed claim is made): fixed 8 substeps
499.428 ms/step (436.883–673.415), adaptive CFL 0.25 max 8 563.610 ms/step
(410.662–783.385, 8 substeps used, reached CFL 0.333), adaptive CFL 0.5 max 3
288.623 ms/step (201.767–318.029, 3 substeps used, reached CFL 0.868). The
substep counts and reached CFL match `ceil(v * dt / (cfl * cell))` clamped to
`max_substeps`; changing substeps changes the simulated flow, so these rows
confirm the control, not a solver speed gain.

## v0.51.0 performance close-out kit

Version 0.51.0 adds one reproducible benchmark command for this machine and for
Cudic's hardware: `openember bench` and the MCP `bench` tool. It writes
`bench-report.json` (schema `openember-bench-report`, version 1) and
`bench-report.md`. Every case is either **measured** with its real value,
range, raw runs and the machine name, or **skipped** with a reason and no
number. A skip is never shown as zero and never guessed. The shipped report
for this release is [docs/benchmarks/v0.51.0.json](benchmarks/v0.51.0.json)
with the same report in Markdown at
[docs/benchmarks/v0.51.0.md](benchmarks/v0.51.0.md).

### Exact commands

The release archive contains the `openember` binary, which carries the `bench`
subcommand (the same command is also in `openember-cli`). Run it from the
unpacked folder. Defaults: `--out-dir .`, `--steps 2`, `--runs 3` (1 to 20),
all cases. `--only sim256,memory,viewport,sparse,vdb` runs a subset.

Linux:

```sh
cd openember-v0.51.0-linux-x86_64
./openember bench --out-dir . --steps 2 --runs 5
```

macOS (the binary may need `chmod +x openember` after unzip):

```sh
cd openember-v0.51.0-macos-arm64   # or openember-v0.51.0-macos-x86_64
./openember bench --out-dir . --steps 2 --runs 5
```

Windows (PowerShell or Command Prompt):

```powershell
cd openember-v0.51.0-windows-x86_64
.\openember.exe bench --out-dir . --steps 2 --runs 5
```

The command prints one line per case and the two output paths, then exits 0.
A failed case is recorded as skipped in the report and does not abort the
other cases. An unknown flag or an invalid `--only` value exits non-zero with
a usage message. The MCP server exposes the same run as the `bench` tool with
the same flag names in its input schema (`out-dir`, `steps`, `runs`, `only`);
the JSON result is the report plus the `json_file` and `md_file` paths.

### What each case measures

| Case id | What it does | Reported value | When it is skipped |
| --- | --- | --- | --- |
| `sim_256_threads_1`, `sim_256_threads_2`, `sim_256_threads_4` | Runs the CPU solver on a 256³ seeded fireball with 1, 2 and 4 worker threads, fixed 1 substep, `--steps` steps per run, `--runs` runs; the value is the median run of ms per step | `ms` per step, with min, max and every raw run | The solver cannot allocate or run 256³ on the host |
| `memory_512` | Allocates and touches the real 512³ host volume fields (density 4 B, temperature 4 B, velocity 12 B per cell; 134,217,728 cells; 20 B/cell) and reports the allocated host bytes | `MiB` allocated (2,560.000 MiB for 512³) | Allocation fails, for example not enough host memory |
| `viewport_frame` | Renders one 1440×900 viewport frame on a real GPU adapter and times it with a GPU timestamp query pair around the frame; headless CPU/llvmpipe adapters are not accepted | `ms` per frame on the named adapter and driver | No hardware GPU adapter, or the adapter has no `TIMESTAMP_QUERY` feature; the reason names the cause |
| `sparse_vs_dense` | At 128³ with 4 threads, alternates the sparse seeded fireball (2,097,152 cells) and a dense volume with every cell filled, `--steps` steps per run, `--runs` runs; the value is the sparse median and `extra` keeps the dense median, min and max | `ms` per step for sparse, with dense median/min/max in `extra` | The 128³ solver cannot run |
| `vdb_sequence_write`, `vdb_sequence_read` | Writes and reads back 3 frames at 64³ with density, temperature, fuel and velocity grids and no compression (seeded fireball), `--runs` runs of the full sequence; read checks the 64³ shape | `ms` per frame | The write or read fails; the reason includes the error, for example a full disk or missing VDB support |

### Measured CPU numbers on this VM

Report `docs/benchmarks/v0.51.0.json`, generated 2026-12-27T22:53:18Z by
app 0.51.0 at commit `6df14f1b8`. **Machine: cloud VM `uw5bp8rgty`**, Ubuntu
24.04.5 LTS, x86_64, AMD Ryzen 7 3800X 8-Core Processor with 4 logical threads
visible, **no hardware GPU** (GPU `none found`, driver `none found`). These are
**VM CPU numbers**, not hardware GPU numbers.

| Case | Status | Value (median) | Min | Max | Machine |
| --- | --- | --- | --- | --- | --- |
| 256³ simulation step, 1 thread | measured | 1429.950 ms/step | 1375.368 | 1626.805 | `uw5bp8rgty` (VM CPU) |
| 256³ simulation step, 2 threads | measured | 894.945 ms/step | 772.539 | 982.589 | `uw5bp8rgty` (VM CPU) |
| 256³ simulation step, 4 threads | measured | 494.348 ms/step | 493.187 | 649.289 | `uw5bp8rgty` (VM CPU) |
| 512³ volume memory footprint | measured | 2560.000 MiB | 2560.000 | 2560.000 | `uw5bp8rgty` (VM CPU) |
| Viewport frame time, GPU timestamps | skipped | — no value | — | — | `uw5bp8rgty` (no GPU adapter: no GPU adapter was found; install a Vulkan or Metal driver) |
| Sparse vs dense step cost, 128³, 4 threads | measured | sparse 76.370 ms/step | 73.155 | 85.643 | `uw5bp8rgty` (VM CPU) |
| Dense volume, same case (in `extra`) | measured | 85.175 ms/step | 76.454 | 96.028 | `uw5bp8rgty` (VM CPU) |
| VDB sequence write, 3 frames, 64³ | measured | 10.568 ms/frame | 7.540 | 11.979 | `uw5bp8rgty` (VM CPU) |
| VDB sequence read, 3 frames, 64³ | measured | 4.484 ms/frame | 4.430 | 4.862 | `uw5bp8rgty` (VM CPU) |

Raw per-run values are in the JSON report. The 256³ rows use 5 runs of 2
steps each; the shared VM varies between runs, so read the min–max range with
the median. The viewport row has no value because this VM has no hardware GPU;
the report records the reason and the UI shows `skipped` with that reason. The
512³ memory row is host volume allocation only (2,560 MiB = 2,684,354,560
bytes = 20 bytes/cell at 134,217,728 cells); it is not a GPU memory claim and
it does not say the 512³ solver ran.

### v0.52.0 baseline compare on this VM

Version 0.52.0 adds `openember bench --compare base.json` (MCP `bench`
argument `compare`, Performance panel Benchmark tab **Load baseline**).
The documented threshold is `BENCH_REGRESSION_THRESHOLD_PERCENT = 10.0` in
`crates/openember-core/src/bench_report.rs`: a case slower by more than 10.0%
sets `passed: false`, the CLI prints the comparison and exits 1, and 0.0%
counts as faster. A case stays `skipped` when either the baseline or the new
report skipped it; a missing or unreadable baseline fails with error code
`compare`. The baseline is read before the new report is written, so
`--compare bench-report.json --out-dir .` compares against the old report;
the new report then replaces it, so keep a repeatable baseline in its own
file and copy it into place before each gate.

Report `docs/benchmarks/v0.52.0.json`, generated 2026-12-28T01:26:26Z by
app 0.52.0 at commit `3a19eabb5`, 8 runs. **Machine: cloud VM `uw5bp8rgty`**,
Ubuntu 24.04.5 LTS, x86_64, AMD Ryzen 7 3800X 8-Core Processor with 4 logical
threads visible, **no hardware GPU** (GPU `none found`, driver `none found`).
These are **VM CPU numbers**, not hardware GPU numbers.

| Case | v0.51.0 baseline | v0.52.0 measured | Change | Compare result |
| --- | --- | --- | --- | --- |
| 256³ simulation step, 1 thread | 1429.950 ms/step | 1598.713 ms/step | +11.8% | slower, regressed |
| 256³ simulation step, 2 threads | 894.945 ms/step | 1037.184 ms/step | +15.9% | slower, regressed |
| 256³ simulation step, 4 threads | 494.348 ms/step | 646.214 ms/step | +30.7% | slower, regressed |
| 512³ volume memory footprint | 2560.000 MiB | 2560.000 MiB | 0.0% | faster |
| Viewport frame time, GPU timestamps | skipped | skipped | — | skipped (either report skipped: no GPU adapter) |
| Sparse vs dense step cost, 128³, 4 threads | 76.370 ms/step | 76.876 ms/step | +0.7% | slower (within threshold) |
| Dense volume, same case (`extra`) | 85.175 ms/step | 85.645 ms/step | +0.6% | part of sparse case |
| VDB sequence write, 3 frames, 64³ | 10.568 ms/frame | 8.785 ms/frame | −16.9% | faster |
| VDB sequence read, 3 frames, 64³ | 4.484 ms/frame | 4.987 ms/frame | +11.2% | slower, regressed |

Result: **FAIL: 4 cases regressed more than 10.0% against the baseline**, exit
code 1. Raw per-run values are in the JSON report. The 1-thread 256³ runs in
v0.52.0 ranged from 1493.804 to 1985.128 ms (median 1598.713); the v0.51.0
raw range already reached 1626.805 ms. No CPU solver code changed in v0.52.0;
the shared VM was under load during the v0.52.0 run (a second measured run on
the same VM gave 1733.425 / 1114.964 / 834.176 ms/step and the same FAIL
result), so the slower numbers are reported as measured and are not claimed
as a solver regression. The gate itself is covered by the CLI and core tests
(pass, regression exit 1, skipped case, missing baseline).

### Blank rows for Cudic's own GPU run

Fill this table only by sending the `bench-report.json` that
`openember bench --out-dir . --steps 2 --runs 5` writes on the hardware
machine. Do not copy the VM CPU numbers into the GPU rows. The viewport row
needs a real GPU adapter with `TIMESTAMP_QUERY`; on this VM it stays skipped.

| Run | Machine | OS | GPU | Driver | Date (UTC) | Commit | 256³ 1 thread (ms/step) | 256³ 2 threads (ms/step) | 256³ 4 threads (ms/step) | 512³ host memory (MiB) | Viewport frame (ms/frame) | Sparse / dense (ms/step) | VDB write / read (ms/frame) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Cudic hardware GPU run |  |  |  |  |  |  |  |  |  |  |  |  |  |
| Cudic second hardware GPU run (optional repeat) |  |  |  |  |  |  |  |  |  |  |  |  |  |

What the hardware run is needed for: the viewport GPU frame time on a real
adapter and the full suite numbers on hardware. The bench viewport case renders
a 1440×900 frame of a 64³ seeded volume through the renderer path; it is **not**
a 256³ GPU-solver or 256³ viewport measurement, and `memory_512` allocates host
fields without running the 512³ app. The still-open roadmap targets of 30 fps
at 256³, a 60 fps viewport at 256³ and a real 512³ app run therefore still need
a separate 256³/512³ GPU app and GPU solver run on Cudic's machine with
`openember benchmark --grid 256 --runs 8` / `openember benchmark --grid 512`
(or the app's performance panel) alongside `openember bench`. Those boxes stay
unticked until those measurements exist; the v0.51.0 report on this VM does
not tick them.

### Hot path work: before and after on this VM

Two hot paths in the simulation step were changed. **Both sides were measured
on this VM (`uw5bp8rgty`, VM CPU, Ubuntu 24.04.5 LTS, AMD Ryzen 7 3800X
8-Core Processor, 4 logical threads, no hardware GPU).** These are VM CPU
numbers and no hardware GPU claim is made.

- **A (before):** the v0.50.0 release binary built from main `b48a9c5e0`.
- **B (after):** the v0.51.0 release binary built from this branch at
  `6df14f1b8`.

Method for the per-pass breakdown: `openember profile --backend cpu --threads 1
--res {64,128} --frames 24 --warmup 4 --substeps 1 --json` on the 64³ and 128³
CPU fireball, 3 ABBA cycles (A B B A, 6 runs for each binary) at each grid,
median of the per-pass median ms. Method for the whole-step cost:
`openember benchmark --backend cpu --threads {1,4} --res {64,128} --steps N
--substeps 1 --runs 1 --json`, 2 ABBA cycles (4 runs each), process CPU time
(user + system from `getrusage(RUSAGE_CHILDREN)`) around the whole invocation
divided by the step count, plus the reported wall ms/step; 64³ used 80 steps,
128³ used 20 steps at 1 thread and 30 steps at 4 threads. The shared VM is
noisy, so the tables give medians and the raw ranges; the per-pass table is
the stable view and the whole-step CPU time separates before from after.

What changed:

1. **Pressure projection.** The red-black Jacobi sweep now runs as a
   single-pass row loop over the grid with the same arithmetic order, and
   `compute_divergence`, `subtract_gradient` and `restrict_residual` use
   interior fast paths that skip boundary checks and process the interior
   2×2×2 residual block directly. The pressure result is verified against the
   existing solver tests and golden hashes in CI.
2. **Advection.** The non-MacCormack (semi-Lagrangian) path loads the eight
   source-cell corner indices once per destination cell and shares them
   across the velocity, density, temperature and fuel trilinear lookups through
   a small `trilerp` helper, instead of reloading corners for each field.
   (The buoyancy pass also skips the turbulence hash when the local
   temperature delta is zero; that pass is not claimed as a separate measured
   speedup because the comparison was within run noise.)

Per-pass profile medians (1 thread, ms per pass, VM CPU `uw5bp8rgty`):

| Grid | Pass | Before A median | After B median | Change | Before raw range | After raw range |
| --- | --- | --- | --- | --- | --- | --- |
| 64³ | Advection | 7.030 | 6.428 | −8.6% | 7.00–7.14 | 6.24–6.45 |
| 64³ | Pressure projection | 9.733 | 6.314 | −35.1% | 9.70–9.93 | 6.22–6.34 |
| 64³ | Buoyancy / forces | 4.488 | 4.299 | −4.2% | 4.30–5.34 | 4.22–4.33 |
| 64³ | Vorticity | 4.154 | 4.149 | roughly flat | 4.15–4.20 | 4.06–4.15 |
| 128³ | Advection | 59.842 | 55.635 | −7.0% | 53.38–64.62 | 50.11–65.10 |
| 128³ | Pressure projection | 90.602 | 58.787 | −35.1% | 79.75–94.42 | 50.33–66.60 |
| 128³ | Buoyancy / forces | 46.065 | 47.175 | +2.4% (noise) | 33.56–54.03 | 36.69–56.10 |
| 128³ | Vorticity | 37.159 | 38.090 | +2.5% (noise) | 31.54–38.96 | 33.47–39.95 |

The two improved hot paths are pressure projection and advection. The 128³
advection raw ranges overlap between A and B, so the 64³ range and the clean
64³ median (−8.6%) are the stronger advection evidence; 128³ still shows a
lower median (−7.0%). No claim is made for vorticity, buoyancy/forces or
turbulence from this run.

Whole-step cost (VM CPU `uw5bp8rgty`, medians of 4 runs each):

| Threads | Grid | Steps per run | Before A CPU ms/step | After B CPU ms/step | CPU change | Before A wall ms/step | After B wall ms/step | Wall change |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 64³ | 80 | 33.48 | 27.72 | −17.2% | 32.67 | 26.83 | −17.9% |
| 1 | 128³ | 20 | 295.99 | 247.18 | −16.5% | 271.27 | 220.62 | −18.7% |
| 4 | 128³ | 30 | 320.40 | 275.41 | −14.0% | 90.00 | 78.58 | −12.7% |

Raw CPU seconds per process for the 1-thread 128³ case: before A
`6.05, 5.79, 5.34, 6.19`; after B `5.21, 4.76, 4.66, 5.13`. For the 1-thread
64³ case: before A `2.68, 2.61, 2.88, 2.67`; after B `2.17, 2.45, 2.26, 2.05`.
For the 4-thread 128³ case: before A `10.15, 9.10, 9.75, 9.48`; after B
`8.01, 7.91, 8.51, 9.08` CPU seconds (wall ms/step before A
`92.95, 83.70, 91.61, 88.39`; after B `78.05, 74.45, 79.10, 87.59`). The
whole-step CPU times separate across the four runs at each setting and show
less work per step; the 4-thread wall times are noisier, consistent with a
shared VM. These percentages are **before/after on this VM CPU only**; no
hardware GPU speedup is claimed.

### Performance panel and captures

The Performance window (J) now has Primer underline tabs **Profile** and
**Benchmark** with Octicon SVGs only. The Benchmark tab shows the last
report, machine and case rows with `measured` or `skipped` status and the
machine name, a **Run benchmark** button (disabled while a run is in flight),
and the empty state **“No benchmark has run yet”** with no placeholder values.
On startup it loads `bench-report.json` from the current folder if it exists;
**Run benchmark** runs the same suite in a worker thread and updates the view
when it finishes. Six 1440×900 captures (empty, filled report, running;
dark and light) are listed in [docs/SCREENSHOTS.md](SCREENSHOTS.md) and viewed
before release:

![The Performance panel Benchmark tab with the empty state in dark mode](../assets/screenshots/ui_primer_bench_empty_dark_1440x900.png)

![The Performance panel Benchmark tab with the empty state in light mode](../assets/screenshots/ui_primer_bench_empty_light_1440x900.png)

![The Performance panel Benchmark tab with the measured report and skipped viewport row in dark mode](../assets/screenshots/ui_primer_bench_report_dark_1440x900.png)

![The Performance panel Benchmark tab with the measured report in light mode](../assets/screenshots/ui_primer_bench_report_light_1440x900.png)

![The Performance panel Benchmark tab running a fresh benchmark in dark mode](../assets/screenshots/ui_primer_bench_running_dark_1440x900.png)

![The Performance panel Benchmark tab running a fresh benchmark in light mode](../assets/screenshots/ui_primer_bench_running_light_1440x900.png)

## Scene materials and camera tools proof (CI software Vulkan, 2026-12-29)

CI job `proof-stills-128` also renders `assets/proofs/scene-materials.ember` at
frame 30, 128³, 1280×720 with `backend == "gpu"` and `fallback == false`
asserted, and CI `workbench-shots` captures
`workbench-desktop-materials-1440x900.png` with the `materials` view: Concrete
ground preset selected, shadow catcher on, sky HDR `assets/samples/sky_dusk.hdr`
loaded and the rotation gizmo rings shown over the volume. The measurements and
timings are in `docs/measurements/0.55.3-desktop.2-item5.md`; proof stills are
`docs/measurements/workbench-desktop-materials-1440x900.png` and
`docs/measurements/scene-materials-f30-128.png` (539,922 bytes, backend gpu,
fallback false; the four 128³ stills rendered in 479 s wall time on software
Vulkan). No hardware GPU, display or Unreal result is claimed (this VM has
none).

## Force falloff shapes, collider handles and curve tools, v0.55.4 (host `rh0l6v20ah`)

Machine: cloud VM host `rh0l6v20ah`, Ubuntu 24.04.5 LTS, x86_64, Intel Xeon
E-2386G CPU at 3.50 GHz with 4 logical threads visible, 15 GiB RAM, **no
hardware GPU**. Software Vulkan is llvmpipe (LLVM 20.1.2, 256 bits) through
Mesa 25.2.8-0ubuntu0.24.04.5; the viewport case is skipped because llvmpipe is
not a hardware GPU. These are **VM CPU numbers**, not hardware GPU numbers.
Release build of commit `54b7dbce4`.

Command:

```sh
openember bench --out-dir /tmp/bench054final --runs 2 --steps 1
```

The report is committed as `docs/benchmarks/v0.55.4.json` and
`docs/benchmarks/v0.55.4.md`, generated 2026-12-29T12:20:53Z.

| Case | Status | Median | Min | Max | Machine |
| --- | --- | ---: | ---: | ---: | --- |
| 256³ simulation step, 1 thread | measured | 1917.544 ms/step | 1868.769 | 1966.318 | `rh0l6v20ah` (VM CPU) |
| 256³ simulation step, 2 threads | measured | 1291.324 ms/step | 1136.239 | 1446.410 | `rh0l6v20ah` (VM CPU) |
| 256³ simulation step, 4 threads | measured | 709.031 ms/step | 631.507 | 786.554 | `rh0l6v20ah` (VM CPU) |
| 512³ volume memory footprint | measured | 2560.000 MiB | 2560.000 | 2560.000 | `rh0l6v20ah` (VM CPU) |
| Viewport frame time, GPU timestamps | skipped | — no value | — | — | `rh0l6v20ah` (llvmpipe software adapter, not a hardware GPU) |
| Sparse vs dense step cost, 128³, 4 threads | measured | sparse 102.874 ms/step | 93.976 | 111.772 | `rh0l6v20ah` (VM CPU) |
| Dense volume, same case | measured | 79.722 ms/step | 77.748 | 81.696 | `rh0l6v20ah` (VM CPU) |
| VDB sequence write, 3 frames, 64³ | measured | 8.442 ms/frame | 8.159 | 8.726 | `rh0l6v20ah` (VM CPU) |
| VDB sequence read, 3 frames, 64³ | measured | 5.206 ms/frame | 4.789 | 5.623 | `rh0l6v20ah` (VM CPU) |

The 256³ rows are 2 runs of 1 step each with fixed 1 substep. The shared VM
was busy during this run (load average about 2.2 on 4 vCPUs), so these values
are higher than the v0.53.0 report on the same machine; use the min–max range
with the median, and do not read the difference as a speed change. No speedup
is claimed. The viewport row is skipped because no hardware GPU adapter is
present. The v0.55.4 changes add force falloff shapes, collider gizmo handles
and curve tools; the solver hot path is unchanged.

## Browser parity and merged-tree housekeeping, v0.56.0 (host `rh0l6v20ah`)

Machine: cloud VM host `rh0l6v20ah`, Ubuntu 24.04.5 LTS, x86_64, Intel Xeon
E-2386G CPU at 3.50 GHz with 4 logical threads visible, 15 GiB RAM, **no
hardware GPU**. Software Vulkan is llvmpipe (LLVM 20.1.2, 256 bits) through
Mesa 25.2.8-0ubuntu0.24.04.5; the viewport case is skipped because llvmpipe is
not a hardware GPU. These are **VM CPU numbers**, not hardware GPU numbers.

The benchmark was run after the v0.55.4 merge (commit `8a5c3a50d`, report
build stamp `0.55.4`, before the v0.56.0 version bump) on the merged main tree:

```sh
./openember bench --out-dir . --steps 2 --runs 5
```

The report is committed as `docs/benchmarks/v0.56.0.json` and
`docs/benchmarks/v0.56.0.md`, generated 2026-12-29T13:35:05Z.

| Case | Status | Median | Min | Max | Machine |
| --- | --- | ---: | ---: | ---: | --- |
| 256³ simulation step, 1 thread | measured | 1935.246 ms/step | 1690.821 | 2000.565 | `rh0l6v20ah` (VM CPU) |
| 256³ simulation step, 2 threads | measured | 1031.158 ms/step | 892.321 | 1100.216 | `rh0l6v20ah` (VM CPU) |
| 256³ simulation step, 4 threads | measured | 683.017 ms/step | 623.763 | 983.250 | `rh0l6v20ah` (VM CPU) |
| 512³ volume memory footprint | measured | 2560.000 MiB | 2560.000 | 2560.000 | `rh0l6v20ah` (VM CPU) |
| Viewport frame time, GPU timestamps | skipped | — no value | — | — | `rh0l6v20ah` (llvmpipe software adapter, not a hardware GPU) |
| Sparse vs dense step cost, 128³, 4 threads | measured | sparse 87.881 ms/step | 84.460 | 96.669 | `rh0l6v20ah` (VM CPU) |
| Dense volume, same case | measured | 88.974 ms/step | 80.788 | 92.674 | `rh0l6v20ah` (VM CPU) |
| VDB sequence write, 3 frames, 64³ | measured | 7.334 ms/frame | 7.230 | 8.103 | `rh0l6v20ah` (VM CPU) |
| VDB sequence read, 3 frames, 64³ | measured | 4.259 ms/frame | 4.023 | 6.331 | `rh0l6v20ah` (VM CPU) |

These are 2-step, 5-run cases (unlike the earlier 1-step, 2-run v0.55.4 run);
the sparse and dense 128³ medians are effectively equal in this run
(87.881 vs 88.974 ms/step). The shared VM was busy, so ranges overlap and the
numbers are not a speed comparison. No speedup is claimed. Older v0.55.4 and
v0.53.0 rows above stay as measured on their own runs. The v0.56.0 changes are
browser-side plus the version envelope; the desktop solver hot path is
unchanged. The viewport row is skipped because no hardware GPU adapter is
present.


## v0.57.0 final-tree benchmark and browser worker numbers (2026-12-29)

`openember-cli bench --out-dir . --steps 2 --runs 5` ran from the v0.57.0
release tree on `rh0l6v20ah` (Ubuntu 24.04.5 LTS, x86_64, Intel Xeon E-2386G
at 3.50 GHz, 4 logical threads, 15 GiB RAM, **no hardware GPU**; software
Vulkan llvmpipe LLVM 20.1.2, Mesa 25.2.8). The report keeps build stamp
`b84549bbf` and is saved as `docs/benchmarks/v0.57.0.{json,md}`.

| Case | Measured | Range |
| --- | ---: | ---: |
| 256³ step, 1 / 2 / 4 threads | 1475.046 / 637.727 / 555.675 ms/step | 1463.386–1830.438 / 626.522–703.889 / 508.962–811.798 |
| 512³ memory footprint | 2560.000 MiB | — |
| Viewport GPU timestamps | skipped | no hardware GPU adapter |
| Sparse / dense 128³ 4 threads | 60.075 / 61.994 ms/step | 51.770–76.922 / 51.867–65.491 |
| VDB sequence write / read 64³ | 6.610 / 3.801 ms/frame | 6.429–92.527 / 3.676–4.262 |

The VM was less busy than in v0.56.0 and ranges overlap; no speedup is
claimed.

Browser check on the same VM in headless Chromium with SwiftShader (software
GL, no hardware GPU), 32³ Campfire Night: the OffscreenCanvas render worker
drew a frame in 249.1 ms wall time with a 10.3 ms longest main-thread timer
gap; the main-thread fallback (`?offscreen=0`) took 287.0 ms wall with a
4.4 ms gap; the 10-frame step+draw probe took 324.1 ms wall with a 23.7 ms
longest gap. The five new AOVs draw distinct images (mean Fuel 10.71, Normal
12.57, Motion Vector 12.49, Shadow 11.30, Scattering 10.66 vs Beauty 41.94 on
Twin Domain at 32³). These are software-raster numbers, not hardware-GPU
frame rates.
