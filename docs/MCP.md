# MCP server and tools

OpenEmber ships an MCP server (`openember-mcp`) that exposes every command in
`openember_core::COMMANDS` as one MCP tool. The CLI and the MCP server parse
and run the same command table and the same `openember-cli` action code, so
arguments, defaults, `--json` output and error codes match. Tools are listed
by `tools/list`; each call returns the command's JSON result in
`structuredContent` and a pretty-printed text copy in `content[0].text`.

Run the server from a checkout or an unpacked release:

```sh
openember-mcp --root /path/to/project-root
```

The working root bounds project and scene paths that a tool may read or
write; paths outside it are rejected with a clear error. Tool arguments map
directly to CLI positional arguments and flags: a boolean flag is a JSON
boolean, a repeatable flag is an array or a single value, and `--json` is
always added by the server (do not pass it as an argument).

## Simulation domains: `domains list` and `domains set`

Version 0.44.0 adds two commands and therefore two MCP tools for the ordered
simulation domains of the Simulation node. Both work on an `.ember` project
and on a bare `.oeg` document. `domains list` also answers for a legacy scene
by reading the preset's graph.

### `domains list`

| Argument | Type | Meaning |
| --- | --- | --- |
| `project` | string, required | `.ember` project or `.oeg` document to read. |

Flags: none beyond the server's implicit `--json`.

Result fields:

- `project`: the path that was read.
- `count`: number of domains.
- `domains`: array in list order. Each entry has `index`, `name`,
  `resolution`, `voxel_size`, `bounds_min`, `bounds_max`, `step_scale`,
  `substeps`, `projection` (`fast`, `balanced`, `quality`), `enabled`,
  `blend` (`replace`, `add`, `max`, `over`), `seed`, `pressure_iterations`,
  `projection_relax`, `advection` (`semi-lagrangian` or `mac-cormack`),
  `subgrid_strength`, `subgrid_scale` and `subgrid_octaves`.

Example MCP call:

```json
{
  "name": "domains list",
  "arguments": { "project": "scene.ember" }
}
```

Example result `structuredContent`:

```json
{
  "version": 1,
  "command": "domains list",
  "ok": true,
  "project": "scene.ember",
  "count": 2,
  "domains": [
    {
      "index": 0,
      "name": "Core",
      "resolution": 24,
      "voxel_size": 0.09,
      "bounds_min": [0.16, 0.04, 0.16],
      "bounds_max": [0.84, 0.96, 0.84],
      "step_scale": 1.0,
      "substeps": 2,
      "projection": "balanced",
      "enabled": true,
      "blend": "replace",
      "seed": 0,
      "pressure_iterations": 20,
      "projection_relax": 1.0,
      "advection": "semi-lagrangian",
      "subgrid_strength": 0.0,
      "subgrid_scale": 4.0,
      "subgrid_octaves": 1
    },
    {
      "index": 1,
      "name": "Embers",
      "resolution": 16,
      "voxel_size": 0.135,
      "bounds_min": [0.28, 0.1, 0.28],
      "bounds_max": [0.72, 0.86, 0.72],
      "step_scale": 1.2,
      "substeps": 2,
      "projection": "fast",
      "enabled": true,
      "blend": "add",
      "seed": 29,
      "pressure_iterations": 6,
      "projection_relax": 1.0,
      "advection": "semi-lagrangian",
      "subgrid_strength": 0.0,
      "subgrid_scale": 4.0,
      "subgrid_octaves": 1
    }
  ]
}
```

### `domains set`

| Argument | Type | Meaning |
| --- | --- | --- |
| `project` | string, required | `.ember` project or `.oeg` document to edit. |
| `assignments` | array of strings, optional | Zero or more edits (below). |

Flags:

| Flag | Type | Meaning |
| --- | --- | --- |
| `out` | string | Save the edited file here instead of in place. |
| `add` | string | Add a new domain with this name. Call again, or use `add=Name` assignments, for more. |
| `remove` | integer | Remove the domain at this index; the last domain is refused. |
| `duplicate` | integer | Duplicate the domain at this index after itself. |
| `move` | string | Move a domain with `from:to`, for example `1:0`. |
| `order` | string | Reorder the whole list to comma-separated indices, for example `1,0`. |

Assignments are strings in one of these forms:

- `0.field=value` (also `domain.0.field=value`, `domains[0].field=value`,
  `domains.0.field=value`, or a bare `field=value` for domain 0) sets a field
  of one domain.
- `add=Name`, `remove=index`, `duplicate=index`, `move=from:to`,
  `order=i,j,k` perform the same list controls as the flags.

Settable fields:

| Field | Value |
| --- | --- |
| `name` | Non-empty text. |
| `resolution` | Whole number 8-256; recomputes `voxel_size` as 2.16 / resolution. |
| `voxel_size` | Positive metres per cell (alias `voxel`). |
| `bounds_min` | Three comma-separated numbers (aliases `min`). |
| `bounds_max` | Three comma-separated numbers (aliases `max`). |
| `step_scale` | Number 0.05-8 (alias `step`). |
| `substeps` | Whole number 1-16. |
| `projection` | `fast`, `balanced` or `quality` (aliases `draft`, `normal`, `accurate`, `high`; field alias `quality`). Writes the preset's starting pressure pair. |
| `enabled` | `true`/`false` (`1`/`0`, `on`/`off`, `yes`/`no`; field alias `enable`). |
| `blend` | `replace`, `add`, `max` or `over` (field alias `blend_mode`). |
| `seed` | Whole number; 0 inherits the node's turbulence seed. |
| `pressure_iterations` | Whole number, clamped 1-128. Kept when edited; reads as Custom when it leaves the preset pair. |
| `projection_relax` | Number 0.1-1.0. |
| `advection` | `semi-lagrangian` or `mac-cormack` (aliases `semi`, `mac`). |
| `subgrid_strength` | Number 0-2. Zero skips the sub-grid pass. |
| `subgrid_scale` | Number 0.1-4, wavelength in cells. |
| `subgrid_octaves` | Whole number 1-4. |

The result has `project`, `set` (the applied edits, in order), `count` and the
updated `domains` array in the same shape as `domains list`. Bad field names,
out-of-range indices and invalid blend/projection names return `ok: false`
with a usage error and leave the file untouched. `domains set` needs an
`.ember` project or `.oeg` document; a legacy scene carries no domain list.

Example MCP call:

```json
{
  "name": "domains set",
  "arguments": {
    "project": "scene.ember",
    "assignments": [
      "0.name=Core",
      "0.resolution=24",
      "add=Embers",
      "1.resolution=16",
      "1.blend=add",
      "1.bounds_min=0.28,0.10,0.28",
      "1.bounds_max=0.72,0.86,0.72"
    ]
  }
}
```

To swap the composite order after that call:

```json
{
  "name": "domains set",
  "arguments": { "project": "scene.ember", "order": "1,0" }
}
```

`domains set` writes and reads every per-domain solver control, for example:

```json
{
  "name": "domains set",
  "arguments": {
    "project": "scene.ember",
    "assignments": [
      "0.projection=quality",
      "0.pressure_iterations=48",
      "0.projection_relax=0.8",
      "0.advection=mac-cormack",
      "0.subgrid_strength=0.6",
      "0.subgrid_scale=2.5",
      "0.subgrid_octaves=3",
      "1.pressure_iterations=999"
    ]
  }
}
```

The last edit clamps to 128. The other domain keeps its own controls.

## Solver tuning on `run`, `benchmark` and `set` (v0.45.0)

The shared command table also puts the solver tuning flags on the MCP `run`
and `benchmark` tools, and the tuning keys on `set` and on the parameter
schema resource:

| MCP input | Type | Meaning |
| --- | --- | --- |
| `projection` | string | `fast`, `balanced` or `quality` (aliases `draft`, `normal`, `accurate`, `high`). |
| `pressure_iterations` | integer | Clamped 1-128; later than `projection`, so it makes the tuning Custom. |
| `projection_relax` | string number | 0.1 to 1.0. |
| `advection` | string | `semi-lagrangian` or `mac-cormack`. |
| `mac_cormack`, `no_mac_cormack` | boolean | Aliases of the scheme; not both. |
| `subgrid_strength` | string number | 0 to 2. |
| `subgrid_scale` | string number | 0.1 to 4. |
| `subgrid_octaves` | integer | 1 to 4. |

The result `solver` object reports `projection` (preset key or `null` for
Custom), `pressure_iterations`, `projection_relax`, `advection`,
`mac_cormack`, `subgrid_strength`, `subgrid_scale` and `subgrid_octaves`. The
`set` tool accepts the same keys as `key=value` pairs; the `openember://parameters`
resource lists them with defaults and current values. Full descriptions are in
[docs/SOLVERS.md](SOLVERS.md).

## Render settings and AOVs (v0.46.0)

The shared command table exposes the same `render settings` arguments through
the MCP `render_settings` tool and the CLI:

| MCP input / assignment | Type | Meaning |
| --- | --- | --- |
| `render_resolution` | integer | Headless render grid, clamped 16-1024. |
| `render_samples` | integer | Samples per frame, clamped 1-1024. |
| `render_quality` | string | `draft`, `balanced` or `high`. |
| `exposure`, `gamma`, `tonemap` | number / string | Exposure stops, display gamma and `linear`, `aces`, `reinhard` or `filmic`. |
| `light_azimuth`, `light_elevation` | number | Key light direction in degrees. |
| `key_direction`, `key_color`, `ambient_color` | x,y,z or r,g,b | Explicit key direction/colour and ambient colour; zeros keep the automatic studio light. |
| `key_temperature`, `ambient_light` | number | Key kelvin and ambient strength. |
| `self_shadow_distance`, `shadow_softness` | number | Self-shadow reach 0.05-4 and shadow softness 0-1. |
| `scatter_albedo`, `scatter_anisotropy`, `multiple_scattering` | r,g,b / numbers | Single-scatter albedo, anisotropy -0.99..0.99 and multiple-scatter fill 0-1. |
| `emission_temperature_ramp`, `emission_density_ramp` | `r,g,b,pos,value;...` | Variable emission intensity stops, up to 8 each. |

`render` gains `--format exr-layers` and the new `--aov` names `beauty`,
`emission`, `density`, `temperature`, `velocity`, `motion-vector`, `depth`,
`normal`, `shadow` and `scattering` (legacy `fuel`, `pressure` and `six-point`
remain). With `--format exr-layers` and no `--aov`, the ten core AOVs are
written as named layers in one EXR. Every field, clamp, migration and AOV
channel is documented in [docs/RENDER.md](RENDER.md).

## Volume tools: `export vdb`, `import vdb` and `vdb` (v0.49.0)

The MCP server exposes the VDB commands from the shared command table beside
the existing tools. Their argument names match the CLI flags with the leading
`--` removed; multi-word flags keep their hyphens, for example `unit-scale`
and `up-axis`.

### `export vdb`

Simulates a scene and writes one OpenVDB file per selected frame into a folder,
one grid per chosen field (`density`, `temperature`, `fuel`, `velocity`).

| Argument | Type | Meaning |
| --- | --- | --- |
| `scene` | string, required | Scene JSON file to simulate. |
| `frames` | string | Frame range: `0..120`, `0-120`, or one number `N` meaning `0..N`; default `0..0`. |
| `fields` | string | Comma-separated `density`, `temperature`, `fuel`, `velocity` or `all`; default all four. Empty or unknown names fail. |
| `out` | string | Destination folder (default `out`). Files are `<scene_stem>_<frame:04>.vdb` directly in it. A path ending in `.vdb` keeps the single-file form (last frame only). |
| `compression` | string | `none` (default), `zip` or `blosc`. |
| `unit-scale` | number or string | Metres per VDB unit stored in the grid transform (default `1.0`; use `0.01` for Unreal centimetres). |
| `up-axis` | string | `y` (default) or `z`; `z` swaps Y and Z in grid dimensions, indices and velocity. |
| `res` | integer | Simulation grid resolution. |
| `allow_large` | boolean | Allow grids above the default size guard, subject to the 512³ limit. |

Result fields: `version`, `command`, `ok`, `scene`, `out`, `bytes`,
`frame_range`, `frames`, `fields`, `grids`, `grid`, `compression`,
`unit_scale`, `up_axis`, `files`, `elapsed_ms`. Example:

```json
{
  "name": "export vdb",
  "arguments": {
    "scene": "scene.json",
    "frames": "0..2",
    "fields": "density,temperature,fuel",
    "out": "out/"
  }
}
```

### `import vdb`

Inspects one `.vdb` file or a numbered sequence for grid names and
statistics, and with `project` adds a **VDB Import** source node whose source
is Density, Temperature or Fuel. The argument names are the same as the CLI
flags in `openember-core`'s command table.

| Argument | Type | Meaning |
| --- | --- | --- |
| `file` | string, required | `.vdb` file to read, or a numbered file / `{frame}` template with `sequence`. |
| `project` | string | `.ember` project to add the VDB Import node to. Omit to inspect only. |
| `out` | string | Where to save the edited project; default writes the project in place. |
| `source` | string | `density` (default), `temperature` or `fuel`. The mapped grid must exist in every file. |
| `sequence` | boolean | Read the path as a numbered sequence. Without `frames`, a numbered file scans its contiguous numbered neighbours. |
| `frames` | string | Sequence range `start..end`, `start-end`, or one number `N` meaning `N..N`. Needs `sequence`. |
| `remap` | string | `nearest` or `trilinear` alone, or comma-separated pairs such as `density=temperature,fuel=temperature,resample=trilinear`. |
| `composite` | string | `union` (default), `add` or `max`: how the import combines with the live sim volume. |
| `scale` | number | Import scale (default 1.0). |
| `threshold` | number | Cells below this stay clear (default 0.0). |
| `offset` | string | Position offset `x,y,z` in metres (default `0,0,0`). |

Result fields: `version`, `command`, `ok`, `file`, `bytes`, `grid` (`size`,
`cell_size`), `grids`, `scalar_grids`, `source`, `source_grid`, `field_map`
(`density`, `temperature`, `fuel`), `resample`, `composite`, `sequence`
(`null` for a single file, else `enabled`, `first_frame`, `last_frame`,
`frames`, `frame_padding`, `files`, `detail` with per-frame `frame`, `file`,
`bytes`, `grid`, `grids`, `scalar_grids`, `source_grid`, `stats`, `minimum`,
`maximum`), `stats`, `minimum`, `maximum`; with `project` also `project`,
`out`, `node_id`, `node`, `type`. Errors for a bad remap field, a missing
mapped grid or `frames` without `sequence` use the `usage` or `vdb` code and
name the scalar grids found in the file.

Sequence example (the same call works through the CLI as `openember-cli
import vdb ...` with the matching flags):

```json
{
  "name": "import vdb",
  "arguments": {
    "file": "fireball_0000.vdb",
    "project": "scene.ember",
    "source": "density",
    "sequence": true,
    "frames": "0..2",
    "remap": "density=temperature,fuel=temperature,resample=trilinear",
    "composite": "max",
    "scale": 1.0,
    "threshold": 0.001,
    "offset": "0,0,0"
  }
}
```

A single-file example is unchanged:

```json
{
  "name": "import vdb",
  "arguments": {
    "file": "fireball_0002.vdb",
    "source": "density",
    "scale": 1.0,
    "threshold": 0.001,
    "offset": "0,0,0"
  }
}
```

### `vdb`

The existing `vdb read <file>` and `vdb write <file> --scene <scene>` tool
reads and writes standalone files. It now also reports and writes the `fuel`
grid alongside `density`, `temperature` and `velocity`. The `vdb` tool takes
the same `unit-scale` and `up-axis` arguments as `export vdb`: `read`
multiplies the stored voxel size by `unit-scale` and swaps Y and Z back for
`z`, and `write` stores `cell_size / unit-scale` with Y and Z swapped for `z`.
See `docs/VDB.md` for accepted grid names and types and how other grids are
handled.

## Performance close-out benchmark: `bench` (v0.51.0, baseline compare in v0.52.0)

`bench` runs the same close-out suite as `openember bench` and writes
`bench-report.json` and `bench-report.md` in `out-dir`. Each case is either
measured with its real value, min, max, raw runs and machine name, or skipped
with a reason and no number. The tool result is the report object plus the
`json_file` and `md_file` paths it wrote.

| Argument | Type | Default | Meaning |
| --- | --- | --- | --- |
| `out-dir` | string (path) | `.` | Folder for `bench-report.json` and `bench-report.md` |
| `steps` | integer | `2` | Timed steps per run for the 256³ and sparse/dense cases |
| `runs` | integer | `3` | Timed runs per case, 1 to 20 |
| `only` | string | all cases | Comma list of `sim256`, `memory`, `viewport`, `sparse`, `vdb` |
| `compare` | string (path) | none | Stored `bench-report.json` baseline; adds a `compare` object with every case classified faster, slower or new, its signed percentage and the pass/fail result |

The report schema is `openember-bench-report` version 1. It records machine,
OS, architecture, CPU, visible threads, GPU, driver, app version, commit (the
build commit embedded by `openember-core/build.rs`, overridable with
`OPENEMBER_COMMIT`) and UTC date. Example call:

```json
{"name": "bench", "arguments": {"out-dir": "bench-out", "runs": 5, "steps": 2}}
```

A subset call, for example `{"only": "vdb", "runs": 1, "steps": 1}`,
returns only those cases. On a machine with no hardware GPU adapter the
viewport case is returned as `status: "skipped"` with its reason and no value;
all other cases still run. The viewport case requires a real GPU adapter with
`TIMESTAMP_QUERY`.

With `"compare": "baseline/bench-report.json"` the result also contains
`compare`: `threshold_percent` (10.0), `passed`, `regressions`, both machines
and dates, and one `cases` entry per case with `status` (`faster`, `slower`,
`new`, `skipped` or `removed`), `baseline`, `current`, `delta_percent` (negative
is faster; absent for new, skipped and removed), `regressed` and a skip reason
when relevant. A case that either report skipped stays `skipped` with no
percentage and never fails the gate. `passed` is false only when a measured
case got slower by more than 10.0%. The CLI prints the same comparison and
exits non-zero on a failed gate; the MCP tool returns the JSON with
`compare.passed` false. Example:

```json
{"name": "bench", "arguments": {"out-dir": "bench-out", "runs": 5, "steps": 2, "compare": "docs/benchmarks/v0.51.0.json"}}
```

See [docs/PERFORMANCE.md](PERFORMANCE.md) for the commands on Windows, macOS
and Linux, what each case measures, the compare threshold, the VM CPU numbers
and the blank rows for a hardware GPU run.

## Adaptive CFL, turbulence force and emitter curves (v0.53.0)

The shared command table adds these inputs to the MCP `run`, `step` and
`benchmark` tools (and their results carry the reported values):

| MCP input | Type | Meaning |
| --- | --- | --- |
| `adaptive_substeps` | boolean | Pick each frame's substep count from the CFL rule (on by default). |
| `no_adaptive_substeps` | boolean | Use the fixed `substeps` count instead. |
| `cfl` | string number | Courant number the adaptive substep count holds, 0.01 to 2.0 (default 0.5; stability limit 1.0). |
| `max_substeps` | integer | Most substeps one frame may take when adaptive substepping is on, 1 to 64. |
| `turbulence_field_strength` | string number | Built-in turbulence force strength, 0 to 100. |
| `turbulence_field_frequency` | string number | Built-in turbulence spatial frequency in cycles per cell, 0.01 to 4. |
| `turbulence_field_octaves` | integer | Built-in turbulence octaves, 1 to 4. |
| `turbulence_field_seed` | integer | Built-in turbulence random seed. |
| `turbulence_field_time_scale` | string number | Built-in turbulence time scale, 0 to 100. |

`--adaptive-substeps` and `--no-adaptive-substeps` cannot be used together.
The `step`, `run` and `benchmark` JSON results include `substeps`, `substeps_used`,
`peak_velocity` and `cfl`; the `solver` object adds `adaptive_substeps`, `cfl`,
`max_substeps`, `turbulence_frequency`, `turbulence_octaves` and
`turbulence_time_scale`. The `set` tool accepts `adaptive_substeps`, `cfl`,
`max_substeps`, `turbulence_frequency`, `turbulence_octaves` and
`turbulence_time_scale` as `key=value` pairs, and the
`openember://parameters` resource lists them with defaults.

The Turbulence Force node (`frequency`, `time_scale`, `animated`, `octaves`,
`strength`, `seed`) and the per-emitter `density_curve` / `temperature_curve`
fields live in `.ember` project JSON and scene JSON. Projects opened or saved
with the `open`, `save` and scene tools keep those fields; the MCP server runs
the same core compiler and solver, so the curves and force fields reach the
simulation on every tool call. See [docs/SOLVERS.md](SOLVERS.md),
[docs/TURBULENCE.md](TURBULENCE.md) and [docs/EMITTERS.md](EMITTERS.md).

## Other domain-facing tools

The rest of the 0.44.0 and 0.45.0 behaviour uses existing tools:

- `graph tree` lists the Simulation node in section `Sim` with its parameter
  count, which now includes the numeric fields of every domain.
- `node` reads or writes named parameters of a node.
- `open` / `save` read and write `.ember` projects; format version 6 keeps
  every domain and upgrades older files silently on load.

The app's Domains tab, viewport picker and save/load path use the same
`SimulationParams::domains` list and the same `DomainRuntime` as these tools.

## 0.53.0 render quality settings

The `render settings` tool also reads and writes `physical_fire`, `fuel_burn_rate`, `soot_density`, `soot_emission`, `blue_emission`, `blue_temperature`, `temperature_min_k`, `temperature_max_k`, `detail_warp`, `scene_on`, `scene_checker`, `scene_ground_size`, `scene_ground_a`, `scene_ground_b`, `scene_ground_colors`, `scene_horizon`, `scene_fog`, `scene_sun` and `supersample`. See [RENDER-QUALITY.md](RENDER-QUALITY.md).


## 0.54.0 ring shape and adaptive proofs

The `node` tool (same as the `node` CLI command) handles the new ring shape on
any Shape node: `kind=ring`, `ring_inner`, `ring_width`, `ring_thickness`,
`ring_noise`, `ring_noise_scale`, `ring_noise_octaves`, `ring_noise_seed`.
Example tool arguments: action `set`, project `campfire.ember`, rest
`Shape kind=ring ring_inner=0.34 ring_width=0.07 ring_thickness=0.045
ring_noise=0.85 ring_noise_scale=8 ring_noise_octaves=3 ring_noise_seed=17`.
`render` still proofs: `--detail 1.0`, `--samples 8` or `6` at 1280x720; the
primary raymarch step is adaptive when the physical fire model is on, with a
maximum step of 4x the base step.

## Falloff shapes, collider handles and curve tools (v0.55.4)

The shared command table adds the `curves` tool beside the existing CLI verb
and MCP tool set (so `tools/list` stays exactly equal to the CLI command
table). Its MCP input names use the same flag names as the CLI:

| MCP input | Type | Meaning |
| --- | --- | --- |
| `project` | string path | `.ember` project file to read or edit. Required. |
| `emitter` | string | Emitter name or `#id` whose curves are read or edited. Required. |
| `out` | string path | Save the edited project to a copy instead of in place. |
| `density-preset` | string | `linear`, `ease-in`, `ease-out` or `pulse`. |
| `temperature-preset` | string | Same preset names for the temperature curve. |
| `mirror-density` / `reverse-density` | boolean | Mirror around 1.0 or reverse age on the density curve. |
| `mirror-temperature` / `reverse-temperature` | boolean | The same two edits on the temperature curve. |
| `copy-density-from` / `copy-temperature-from` | string | Source emitter name or `#id` to copy that curve from. |

The JSON result carries both curves (`points` with `age` and `value`, plus
`enabled`), `changed`, `saved` and the emitter name/id. Copy runs before
preset, and preset before mirror and reverse. An unknown preset returns exit
code 1 and error code `usage`.

Force falloff shapes are reached through the existing `node` tool:
`node set project.ember Force falloff_shape=sphere` (or `box`, `cylinder`);
`node get` and `node list` show the same field, and `.ember` project JSON keeps
`falloff_shape`. Collider nodes and their handles use the existing `graph tree`
(section Colliders), `node get/set` and project `open`/`save` tools; all
collider fields round-trip in `.ember` and scene JSON. The MCP server runs the
same core compiler and solver, so a box/sphere/cylinder force reaches the
simulation on the next `run`, `step` or `benchmark` call.
