# Solver tuning parity

> **v0.45.0 update.** The presets are now Fast, Balanced and Quality, and every
> control also lives per domain. See [docs/SOLVERS.md](SOLVERS.md) for the
> current guide; this page records the v0.41.0 work. `accurate` and `high`
> still parse as Quality aliases, and `subgrid_scale = 6.0` is clamped to 4.0
> by the panel.

Version 0.41.0 closes solver tuning parity across the Node Details panel, scene
JSON, the CLI and the MCP server. The Simulation node's **Solver** tab has
projection quality presets, the pressure iteration count, the MacCormack
advection switch and sub-grid turbulence strength, using Primer controls,
Octicon badges and the shared Node Details row chips.

## Controls

| Control | Field | Range | Default |
| --- | --- | --- | --- |
| Projection quality | `projection_relax` + `pressure_iterations` preset | Fast / Balanced / Accurate | Balanced |
| Pressure iterations | `pressure_iterations` | 1 to 128 | 20 |
| Projection smooth weight | `projection_relax` | 0.1 to 1.0 | 1.0 |
| MacCormack advection | `mac_cormack` | off / on | off |
| Sub-grid turbulence strength | `subgrid_strength` | 0 to 2 | 0 |
| Sub-grid turbulence scale | `subgrid_scale` | 0.1 to 4 | 4 |

### Projection quality presets

The presets write both numbers at once:

| Preset | CLI / JSON name | Pressure iterations | Smooth weight | Jacobi sweeps per multigrid level |
| --- | --- | --- | --- | --- |
| Fast | `fast` (alias `draft`) | 6 | 1.0 | 1 |
| Balanced | `balanced` (alias `normal`) | 20 | 1.0 | 2 |
| Accurate | `accurate` (alias `high`) | 64 | 0.9 | 4 |

Any other pair of numbers is a **Custom** tuning: the iteration count and
weight are kept as stored and the sweeps per level stay at 2, the depth every
release before the presets used. `ProjectionPreset::parse` accepts the new
names and the old draft/normal/high aliases.

The selected preset in the Node Details Solver tab shows an accent check
Octicon. The rows use Octicons `hash` (pressure iterations), `sliders`
(projection smooth weight), `workflow` (MacCormack), `graph` (sub-grid
strength) and `diamond` (sub-grid scale), with the normal Node Details chip
and right-click menu for override state, reset and randomize. No typed glyphs
or emoji are used.

## Scene JSON round trip

The fields live on every Simulation node as `pressure_iterations`,
`projection_relax`, `mac_cormack`, `subgrid_strength` and `subgrid_scale`, with
serde defaults. A scene or project saved from the app or CLI reopens with the
same solver tuning. Old scenes that lack the newer fields load with defaults:
`pressure_iterations = 20`, `projection_relax = 1.0`, `mac_cormack = false`,
`subgrid_strength = 0.0`, `subgrid_scale = 4.0`.

The `set` command also accepts:

- `projection=fast|balanced|accurate` (or `draft|normal|high`; writes both
  pressure numbers),
- `pressure_iterations`, `projection_relax`, `mac_cormack` (`true|false`),
  `subgrid_strength`, `subgrid_scale`.

## CLI

### `openember run <scene>`

The shared tuning flags apply to the scene before the run:

| Flag | Meaning |
| --- | --- |
| `--projection fast\|balanced\|accurate` | Apply the preset's iterations and smooth weight |
| `--pressure-iterations N` | Pressure solve iterations, 1 to 128 |
| `--projection-relax F` | Smooth weight, 0.1 to 1.0 |
| `--mac-cormack` | Turn MacCormack second-order advection on |
| `--no-mac-cormack` | Turn MacCormack second-order advection off |
| `--subgrid-strength F` | Sub-grid turbulence strength, 0 to 2 |

The JSON result carries a `solver` object with `projection` (preset key or
`null` for Custom), `pressure_iterations`, `projection_relax`, `mac_cormack`
and `subgrid_strength`. Later flags win over an earlier `--projection`; for
example `--projection accurate --pressure-iterations 12` gives Custom with 12
iterations and 0.9 smooth weight. `--mac-cormack` and `--no-mac-cormack` cannot
be used together.

### `openember benchmark`

`benchmark` accepts the same six flags and applies them to the benchmark
parameters after the fixed benchmark workload is built. The JSON result has the
same `solver` object. `--projection` and the other tuning flags do not change
the `--matrix` workload; the matrix keeps its fixed substeps sweep.

Example:

```sh
openember benchmark --backend cpu --threads 4 --res 64 --steps 10 \
  --projection accurate --mac-cormack --subgrid-strength 0.4 --json
```

## MCP

Every flag above is in the shared `openember_core::COMMANDS` table. The MCP
server's `run` and `benchmark` tools expose the same inputs and run the same
CLI code. `tools/list` shows:

- `projection`: string, `fast`, `balanced` or `accurate`
- `pressure_iterations`: integer
- `projection_relax`: string number
- `mac_cormack`: boolean
- `no_mac_cormack`: boolean
- `subgrid_strength`: string number

## Defaults and the golden hashes

The golden look hash `0x48a7b2e9b41e16c4` and full look hash
`0xef27bc9c0005b1fe` are unchanged. At default tuning MacCormack is off and
sub-grid strength is zero, and the solver takes the exact path it took in
v0.40.0. The existing golden and rendered-frame tests are unchanged. Turning
MacCormack on or raising sub-grid strength is an explicit artist choice and may
change the look, as expected.

## Measured before and after

See [docs/PERFORMANCE.md](docs/PERFORMANCE.md) for the v0.41.0 benchmark
section, with the machine name, backend, before and after numbers, and the
software Vulkan label for the software captures. No hardware-GPU claim is made.
