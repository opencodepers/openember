# Solver tuning: quality, iterations, advection and sub-grid turbulence

Version 0.45.0 completes solver tuning on the Simulation node. The same six
controls appear on the node's **Solver** tab, on every domain in the **Domain**
tab, in `.ember` projects, in the CLI flags and in the MCP tools. Old files
load with the defaults below.

## Controls

| Control | Node field | Domain field | Range | Default |
| --- | --- | --- | --- | --- |
| Projection quality | `projection` + `pressure_iterations` + `projection_relax` | `projection` + `pressure_iterations` + `projection_relax` | Fast / Balanced / Quality | Balanced |
| Pressure iterations | `pressure_iterations` | `pressure_iterations` | 1 to 128 | 20 |
| Projection relaxation | `projection_relax` | `projection_relax` | 0.1 to 1.0 | 1.0 |
| Advection scheme | `mac_cormack` (`advection` in the CLI and MCP) | `advection` | Semi-Lagrangian / MacCormack | Semi-Lagrangian |
| Sub-grid strength | `subgrid_strength` | `subgrid_strength` | 0 to 2 | 0 |
| Sub-grid scale | `subgrid_scale` | `subgrid_scale` | 0.1 to 4 cells | 4 |
| Sub-grid octaves | `subgrid_octaves` | `subgrid_octaves` | 1 to 4 | 1 |

## Adaptive CFL substepping (v0.53.0)

The solvers can choose each frame's substep count from the flow instead of a
fixed count. Both the CPU and GPU solver measure the peak cell velocity `v`
(m/s) and compute

```
n = ceil(v * dt / (cfl * cell_size))
```

clamped to `1..=max_substeps`. The documented stability limit is **CFL 1.0**:
one cell of advection per substep. The default CFL is **0.5**, the value every
earlier release used. CFL accepts 0.01 to 2.0 and max substeps accepts 1 to 64.
Turning **Adaptive substeps** off uses the fixed `substeps` count; the fixed
`substeps` value also remains the ceiling for old files whose `max_substeps`
is zero.

| Control | Node field | Range | Default |
| --- | --- | --- | --- |
| Adaptive substeps | `adaptive_substeps` | on / off | on |
| CFL number | `cfl` | 0.01 to 2.0 | 0.5 |
| Max substeps | `max_substeps` | 1 to 64 | 8 |
| Fixed substeps | `substeps` | 1 to 16 | 8 in scenes, 2 in presets |

Simulation → **Simulation** tab shows the toggle and rows. Results of `run`,
`step` and `benchmark` report `substeps_used`, `peak_velocity` and the reached
`cfl` (`peak * (dt / n) / cell_size`), and the Performance panel shows the live
substeps, peak velocity and reached CFL. `openember-cli run`, `step` and
`benchmark` accept `--adaptive-substeps`, `--no-adaptive-substeps`, `--cfl`
and `--max-substeps`; they cannot combine the two adaptive switches. `set`
accepts `adaptive_substeps=true|false`, `cfl=<number>` and
`max_substeps=<whole number>`. The MCP tools share the same flags and keys.

## Projection quality presets

A preset is the starting point for the pressure solve. It writes the pressure
iteration count, the relaxation per Jacobi sweep and the number of sweeps per
multigrid level:

| Preset | File, CLI and MCP name | Pressure iterations | Relaxation | Sweeps per level |
| --- | --- | ---: | ---: | ---: |
| Fast | `fast` (aliases `draft`) | 6 | 1.0 | 1 |
| Balanced | `balanced` (aliases `normal`) | 20 | 1.0 | 2 |
| Quality | `quality` (aliases `accurate`, `high`) | 64 | 0.9 | 4 |

The relaxation is a weighted Jacobi step: `0.9` moves each pressure cell 90%
of the way to its new value per sweep, which damps the high-frequency error
that a plain sweep can leave. Fewer sweeps per level cost less time and leave
more divergence; more sweeps with a softer relaxation smooth the pressure
field more. The default Balanced pair (20 iterations, 1.0 relaxation, 2 sweeps
per level) is the exact path every release before the presets used, so the
default solver output is unchanged.

A pair that no preset names reads as **Custom**. The node's and the domain's
iteration count is then its own control: the panel offers a slider and a
number field, both clamped to 1 through 128. The solver derives sweeps per
level from a Custom count as `ceil(iterations / 10)` clamped to 2 through 8,
so the floor keeps the old two-sweep depth (Fast is the one-sweep preset).
Counts of one or two keep the old one coarse sweep too, so the low-iteration
physics path stays bit-identical. Pressing a preset writes its
pair again; editing the count afterwards keeps the user's value, including
after save and reopen.

## Pressure iteration count

Pressure iterations control how hard the multigrid pressure solve works. The
count is clamped to 1 through 128 in the panel, the CLI, the MCP tools, the
domain normaliser and the project loader. The preset sets the starting value.
A value the user enters is kept: it is saved in `.ember` and read back as
Custom until a preset is pressed again.

## Advection scheme

The dropdown has two entries:

- **Semi-Lagrangian** (`semi-lagrangian`, the default): one first-order
  backtrace per cell. Velocity, density, temperature and fuel share the trace.
- **MacCormack** (`mac-cormack`): a second-order correction. After the
  first-order sample, the solver samples forward from the backtraced point and
  adds half the difference, then clamps every component to the minimum and
  maximum of the eight cells of the first-order stencil. The clamp is the
  limiter that keeps a fast-moving sharp front from overshooting into a new
  minimum or maximum, so MacCormack stays stable and bounded.

`--mac-cormack` and `--no-mac-cormack` remain as aliases of the scheme flag on
`run` and `benchmark`; `--advection` takes `semi-lagrangian` or `mac-cormack`.
The default stays Semi-Lagrangian, so the default output is bit-identical to
earlier releases.

## Sub-grid turbulence

Sub-grid turbulence adds velocity detail the grid cannot resolve. It is a
**seeded curl noise** applied to velocity after advection and before buoyancy,
vorticity and the pressure projection, so the projection removes its remaining
divergence and the detail shows in the simulation and the render.

For each octave, the solver builds a smooth vector potential from three
separable sine products and takes its analytic curl. The field is
divergence-free in the continuous limit, so the projection has little to do.
Each further octave halves the wavelength (`scale / 2^octave`) and halves its
amplitude, giving finer eddies with less energy. The seed is the domain's
`seed` (the node's `turbulence_seed` when the domain seed is zero), so the same
seed and controls give the same velocity bits on every run and a different
seed gives a different field. The total push is capped at 1.5 velocity units
per substep, the same cap the force pass uses, so one substep cannot blow the
grid up.

- **Strength** 0 skips the pass completely, so zero strength keeps the old
  output bits and costs no time. Range 0 to 2.
- **Scale** is the wavelength in cells of the first octave, 0.1 to 4 (values
  below one cell are held to one cell inside the pass).
- **Octaves** is 1 to 4; one octave is the single-scale field earlier versions
  drew, so old files with a strength load with the same octave count.

## How the controls interact

- The projection preset or Custom iteration count sets how accurately the
  velocity is made divergence-free. Sub-grid curl noise adds almost no
  divergence, so its detail survives the projection; MacCormack keeps sharp
  density, temperature and fuel fronts sharper for longer, which the projection
  and the look see directly.
- Projection relaxation and sweeps per level both change convergence; the
  iteration count chooses the level of work. On the default Balanced pair the
  result is bit-identical to v0.44.0.
- Advection runs before sub-grid turbulence. Sub-grid turbulence writes
  velocity before the force pass and the projection. MacCormack and sub-grid
  strength zero are the defaults and together keep the golden look hash
  `0x48a7b2e9b41e16c4` and full look hash `0xef27bc9c0005b1fe`.
- Every domain owns its own preset, iteration count, relaxation, advection
  scheme, sub-grid strength, scale and octaves. Domains step independently and
  blend afterwards, so changing one domain never changes another domain's
  fields.

## In the panel

Node Details has a **Solver** tab with three preset buttons (each with an
Octicon and an accent check on the selected preset), the pressure iteration
slider and number field, projection relaxation, the advection scheme dropdown,
sub-grid strength, scale and octaves. The **Domain** tab repeats the same
controls for the selected domain above the Grids list. All rows use Primer
tokens in light and dark, Octicon SVG icons and the shared row chips, with no
typed glyphs or emoji.

## In `.ember` files

`SimulationParams` stores `pressure_iterations`, `projection_relax`,
`mac_cormack`, `subgrid_strength`, `subgrid_scale` and `subgrid_octaves`.
Every `SimDomain` stores `projection`, `pressure_iterations`,
`projection_relax`, `advection`, `subgrid_strength`, `subgrid_scale` and
`subgrid_octaves`. `PROJECT_VERSION` is 6; the fields are additive and serde
defaults fill older files. An old domain without the new fields falls back to
its preset's pair and to Semi-Lagrangian, strength 0, scale 4 and one octave.
An old `accurate` or `high` domain loads as Quality.

## CLI and MCP

`openember run` and `openember benchmark` accept:

| Flag | Meaning |
| --- | --- |
| `--projection fast\|balanced\|quality` | Preset pair (`draft`, `normal`, `accurate` and `high` also accepted) |
| `--pressure-iterations N` | Clamped 1 to 128 |
| `--projection-relax F` | 0.1 to 1.0 |
| `--advection semi-lagrangian\|mac-cormack` | Advection scheme |
| `--mac-cormack`, `--no-mac-cormack` | Boolean aliases; the two cannot be combined |
| `--subgrid-strength F` | 0 to 2 |
| `--subgrid-scale F` | 0.1 to 4 |
| `--subgrid-octaves N` | 1 to 4 |
| `--adaptive-substeps`, `--no-adaptive-substeps` | Adaptive CFL on or off; the two cannot be combined |
| `--cfl F` | Courant number 0.01 to 2.0 (default 0.5) |
| `--max-substeps N` | 1 to 64 |

Later flags win over an earlier `--projection`. The JSON `solver` object has
`projection` (preset key or `null` for Custom), `pressure_iterations`,
`projection_relax`, `advection`, `mac_cormack`, `subgrid_strength`,
`subgrid_scale` and `subgrid_octaves`. `openember set` accepts `projection`,
`pressure_iterations`, `projection_relax`, `advection`, `mac_cormack`,
`subgrid_strength`, `subgrid_scale` and `subgrid_octaves`; `openember domains
list` and `domains set` read and write every per-domain control through
`0.field=value`, for example `0.advection=mac-cormack`,
`0.subgrid_octaves=3`, `0.pressure_iterations=48`.

Every flag and command is in the shared command table, so the MCP server's
`run`, `step`, `benchmark`, `set`, `domains list` and `domains set` tools expose
the same inputs and run the same code. The v0.53.0 inputs are
`adaptive_substeps`, `no_adaptive_substeps`, `cfl` and `max_substeps` on `run`,
`step` and `benchmark`, and `adaptive_substeps`, `cfl` and `max_substeps` on
`set`; results report `substeps_used`, `peak_velocity` and `cfl`.
`docs/MCP.md` lists the fields.

## Determinism, golden hashes and stability

- Same seed and controls give bit-identical fields on the CPU solver and on
  the seeded sub-grid path; different seeds differ. The exact sub-grid golden
  hash is recorded on Linux glibc: Windows and macOS system trig can differ in
  the last bits of the sub-grid field, while same-seed determinism holds on
  each platform.
- The v0.44.0 golden look hash `0x48a7b2e9b41e16c4` and full look hash
  `0xef27bc9c0005b1fe` are unchanged. The solver golden hashes for 16³ after
  8 steps with the test seed are: default `0x89d59cad62a81eeb`, Fast
  `0x87bc883c975ae36e`, Quality `0xc9ff2c16a71ee93e`, MacCormack
  `0x6ec37c1f8ce162f3` and three-octave sub-grid `0x01a5e74cbb55ff68`.
- A fast-moving sharp block stepped 60 times with MacCormack and four
  substeps stays finite, keeps density and temperature bounded and never
  exceeds its speed bound.

## Rejected for changing floating-point order

No throughput change was made in v0.45.0 that could alter the bits of the
default path. These ideas were rejected:

- Fusing the advection and sub-grid passes, or the buoyancy, vorticity and
  turbulence passes, changes the rounding order of the velocity sum.
- Reordering the pressure Jacobi sweep or the red-black neighbour sums changes
  the floating-point reduction order and the golden bits.
- Fusing domain compositing into the solver step changes the blend order.
- A parallel floating-point reduction for the CFL maximum or pressure residual
  changes tie-breaking and the CFL substep count.
- Replacing the vector potential curl with finite differences changes the
  sampled values and is not bit-identical to the analytic curl.

The only new default-path code is dead at defaults: strength zero skips the
sub-grid pass, Semi-Lagrangian is the old advection, and Balanced is the old
pressure pair with two sweeps per level. The CPU sub-grid and MacCormack paths
are deterministic parallel slabs over rows, so worker count does not change
their bits.

## See also

- [docs/PERFORMANCE.md](PERFORMANCE.md): v0.45.0 ABBA numbers on `uw5bp8rgty`,
  with software Vulkan labelled and no speedup claimed unless ranges support it.
- [docs/MCP.md](MCP.md): every domain and solver tool field.
- [docs/SIMULATION.md](SIMULATION.md): the domain list and runtime.
- [docs/SOLVER.md](SOLVER.md): the v0.41.0 tuning guide.

## Force falloff shapes (v0.55.4)

`ForceParams` adds `falloff_shape` (`box` default, `sphere`, `cylinder`),
compiled into `CompiledForce.falloff_shape`, `ForceSpec.falloff_shape` (GPU
uniform u32 at the old `pad2` slot) and the CPU fallback. Box keeps the full
`size` extents; sphere uses radius `size[0] / 2`; cylinder is along Y with
radius `size[0] / 2` and height `size[1]`. Volume, particle and Both force
modes use the same shape weight, so GPU and CPU fallback agree and old files
load as boxes.
