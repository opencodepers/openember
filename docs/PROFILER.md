# OpenEmber profiler

The profiler records one timing record per frame across the simulation,
renderer and UI. The Performance panel, `openember profile` and the MCP
`profile` tool all read the same `openember-core` profiler and print the same
JSON report (schema version `1`).

## Passes

Ten passes appear in a fixed order. On the CPU solver the simulation passes
are timed around their CPU work; the render and UI passes stay `0` in the
headless CLI. On `wasm32-unknown-unknown` there is no clock import, so the web build stores
zero pass times; the Performance panel and CLI run on native targets only.
In the app, the GPU submission times are the **CPU time to
encode and submit each pass group**, not GPU kernel durations. That is what a
CPU profiler can measure without timestamp queries, and it shows where a
frame spends host time. The renderer passes are timed around command encoding
and submission; `UI draw` is egui layout and tessellation plus UI submission.

| Pass | Key | CPU solver | GPU solver (encode/submit) | Renderer |
| --- | --- | --- | --- | --- |
| Advection | `advection` | advect + boundaries | `encode_advect` | |
| Buoyancy / forces | `buoyancy_forces` | sub-grid + hook + buoyancy + turbulence | sub-grid + force pass + turbulence + boundaries | |
| Vorticity | `vorticity` | curl + confinement | curl + confinement | |
| Pressure projection | `pressure_projection` | pressure solve + boundaries | divergence + halo + projection | |
| Density | `density` | open-top outflow | `encode_fields` | |
| Temperature / combustion | `temperature_combustion` | combustion + relax + solids + final boundaries | `encode_gradient_scalars` | |
| Self-shadow | `self_shadow` | | | depth + blur chain |
| Particles | `particles` | | | depth + sprite draws |
| Volume raymarch | `volume_raymarch` | | | raymarch + accumulation + bloom + tone map |
| UI draw | `ui_draw` | | | layout, tessellation and UI submission |

Each record also stores the frame index, total simulation milliseconds, total
render milliseconds, grid dimensions, thread count, device name, substeps,
pressure V-cycles and pressure residual.

## Ring, capture and aggregates

- The live ring keeps the last **240** frames (`PROFILE_RING`). The Performance
  panel reads the ring for the live budget bar and the **120-frame**
  (`PROFILE_SPARKLINE`) pass sparklines.
- Starting a capture appends every frame to the capture list, capped at
  10,000 frames. Stopping keeps the captured frames for the aggregates and
  export. With no capture frames, aggregates fall back to the ring.
- Each pass and the total have `min`, `median`, `mean`, `p95` and `max`.
  The median is the average of the two middle values for an even count; p95 is
  nearest-rank.
- The **steady** aggregate skips the first **30** captured frames
  (`PROFILE_WARMUP_SKIP`), after the warm-up. `all` covers every captured
  frame. The CLI also accepts `--warmup N` (default 30), which runs warm-up
  steps before the capture starts.
- A pass is flagged `over_budget` when its median is above the frame budget in
  milliseconds. The total is flagged with the same rule. The budget defaults
  to 16 ms and is editable in the Performance panel or with `--budget`.

## Performance panel and hotkey

The **Performance** panel opens with the **J** key (or the command id
`profiler` in Edit → Keybindings…), which also starts a capture; pressing
**J** again closes the panel and stops the capture. `docs/HOTKEYS.md` lists it.
The Panel is built from Primer tokens and components with Octicon SVGs only.
It shows the current frame budget bar, the per-pass table (pass, median ms,
percent of frame, 120-frame sparkline, over-budget badge), aggregate rows for
the steady state (min, median, mean, p95, max), warning badges, Start/Stop
capture, Export JSON and the frame budget field. Export writes
`openember-profile.json` in the current folder.

## Pressure controls and solver allocations

The CPU pressure projection keeps the fixed, zero-initialised, one V-cycle
path by default. That path reproduces the saved output and the golden hashes,
so it is unchanged.

The opt-in controls are:

- **Warm start**: `--pressure-warm-start` (or
  `CpuSolver::set_pressure_warm_start(true)`). The fine-grid pressure starts
  from the previous frame's pressure instead of zero. The GPU solver has the
  same opt-in warm start (it skips the pressure clears).
- **Convergence control**: `--pressure-tolerance <r>` and
  `--pressure-cycles <n>` (CPU only), with
  `CpuSolver::set_pressure_convergence(tolerance, max_cycles)`. A tolerance
  above zero measures the maximum absolute residual of the smoother equation
  (`-rhs - (6p - sum)`) after each V-cycle and stops when it is at or below the
  tolerance or at `max_cycles`, whichever comes first. A tolerance of zero
  runs exactly `max_cycles` cycles without measuring. Each frame record carries
  `pressure_cycles` and `pressure_residual`; the CLI text summary prints the
  last captured frame's values, and `--json` includes them in `frames`.

Warm start changes the numerical pressure initial guess, so leaving it on by
default would change the simulation output. It stays off by default and the
measured warm-start/convergence behaviour is recorded in
`docs/PERFORMANCE.md`. The GPU fast projection path now checks
`SimParams.pressure_tolerance` with a per-sweep residual readback and early
exit (v0.64.0, `docs/measurements/v0.64.0-item3.md`); this `profile` CLI still
captures the fixed GPU V-cycle preset, so its `--pressure-tolerance` and
`--pressure-cycles` convergence flags remain CPU-only.

**Grid buffers and allocations.** `CpuSolver` preallocates its grid buffers
once and reuses them every frame; the worker pool now runs borrowed slab tasks
through a fixed task pointer instead of boxing one closure per slab, and the
prolongation weights are cached on each pressure level. The integration tests
`crates/openember-core/tests/allocations.rs` install a counting global
allocator, warm up a 64³ solver with 4 threads and assert that ten steady-state
frames (and five warm-start frames) make **0 heap allocations**. The GPU
inject pass reuses its host packing buffer across frames and slabs.

## CLI

```sh
# 120 captured frames after 30 warm-up steps, 64³ CPU, JSON report
openember profile --backend cpu --res 64 --frames 120 --warmup 30 --substeps 1 --budget 16 --json

# Write the same report to a file (text summary still prints)
openember profile --backend cpu --res 128 --frames 120 --export openember-profile.json

# Opt-in pressure warm start and convergence control
openember profile --backend cpu --res 128 --pressure-warm-start \
  --pressure-tolerance 0.05 --pressure-cycles 8 --json
```

Flags: `--json`, `--res N`, `--allow-large`, `--frames N` (default 120),
`--warmup N` (default 30), `--substeps N` (default 1), `--budget ms`
(default 16), `--backend auto|cpu|gpu`, `--threads 1..64`,
`--pressure-warm-start`, `--pressure-tolerance`, `--pressure-cycles`,
`--export path.json`. `--json` prints one JSON object with the report fields
plus the CLI envelope (`version`, `command`, `ok`) used by every OpenEmber
command.

The MCP tool `profile` is generated from the same shared command table, so it
takes the same flags as JSON properties (flags that take a value are passed as
strings, for example `"budget": "16"`) and returns the same report JSON in
`structuredContent` (inside the common MCP envelope). No separate code path
exists.

## JSON schema (version 1)

Top-level fields:

| Field | Meaning |
| --- | --- |
| `schema_version` | `1` |
| `budget_ms` | Frame budget in milliseconds |
| `warmup_skip` | Frames skipped by `steady` (30) |
| `grid` | `[nx, ny, nz]` of the captured grid |
| `threads` | Worker threads the CPU solver used (1 for GPU) |
| `device` | Device name string |
| `substeps` | Fixed substeps per step |
| `frames` | Captured frame records |
| `aggregates` | `{ "all": ..., "steady": ..., "warmup_skip": 30 }` |
| `pressure_warm_start` | Whether pressure warm start was requested |
| `pressure_tolerance` | Residual tolerance (0 = fixed cycles) |
| `pressure_max_cycles` | Maximum V-cycles per projection |

Each frame record has `frame`, `passes` (object keyed by the pass keys above),
`total_sim_ms`, `total_render_ms`, `grid`, `threads`, `device`, `substeps`,
`pressure_cycles` and `pressure_residual`. Each aggregate has `frames`,
`budget_ms`, `total`, `sim`, `render`, `passes` and `over_budget_passes`.
`total`, `sim`, `render` and each pass are timing summaries:
`{ "min_ms", "median_ms", "mean_ms", "p95_ms", "max_ms", "over_budget" }`.

Example (abridged):

```json
{
  "schema_version": 1,
  "budget_ms": 16.0,
  "warmup_skip": 30,
  "grid": [64, 64, 64],
  "threads": 4,
  "device": "CPU reference solver",
  "substeps": 1,
  "frames": [],
  "aggregates": {
    "all": { "frames": 120, "budget_ms": 16.0, "total": { "min_ms": 12.3, "median_ms": 16.4, "mean_ms": 17.0, "p95_ms": 21.0, "max_ms": 30.2, "over_budget": true }, "passes": {}, "over_budget_passes": [] },
    "steady": { "frames": 90, "budget_ms": 16.0, "total": { "min_ms": 12.3, "median_ms": 16.0, "mean_ms": 16.8, "p95_ms": 20.4, "max_ms": 28.0, "over_budget": false }, "passes": {}, "over_budget_passes": [] },
    "warmup_skip": 30
  },
  "pressure_warm_start": false,
  "pressure_tolerance": 0.0,
  "pressure_max_cycles": 1
}
```
