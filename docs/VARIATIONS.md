# Export variations

Version 0.41.0 adds a seeded export variation plan to the Export variations
window, the CLI and the MCP server. A plan makes a full preview list before
anything renders. Run batch sends the whole list through the existing render
queue as **one batch job**, with one subfolder per variation and a JSON
manifest.

## The window

Open **Export → Export variations…** in the desktop app. The Primer window is
available in the light and dark themes and has three parts:

1. **Plan** — a seed and the number of variations (1 to 64).
2. **Varied parameters** — one row per known parameter with an enable
   checkbox, a mode (`Min/max` or `Step`), and `Min`, `Max` and `Step` fields.
3. **Preview list** — every variation row with its name, row seed, the varied
   values, the output folder and a **Use** button.

The plan is saved in the scene document as `variation_plan`, so a saved
project reopens with the same seed, count and axes.

| Parameter key | Label | Default min | Default max | Step | Whole |
| --- | --- | --- | --- | --- | --- |
| `pressure_iterations` | Projection iterations | 8 | 36 | 4 | yes |
| `subgrid_strength` | Sub-grid turbulence | 0 | 0.8 | 0.1 | no |
| `resolution` | Grid resolution | 48 | 64 | 16 | yes |
| `projection_relax` | Projection smooth weight | 0.8 | 1.0 | 0.05 | no |
| `mac_cormack` | MacCormack advection | 0 | 1 | 1 | yes |
| `subgrid_scale` | Sub-grid scale | 2 | 6 | 0.5 | no |
| `frames` | Frames per run | 6 | 14 | 2 | yes |
| `fuel` | Emitter fuel multiplier | 0.6 | 1.6 | 0.1 | no |
| `rate` | Particle rate multiplier | 0.6 | 1.6 | 0.1 | no |
| `buoyancy` | Buoyancy | 0.4 | 1.4 | 0.1 | no |
| `vorticity` | Vorticity | 0.1 | 1.0 | 0.1 | no |
| `turbulence` | Turbulence | 0 | 1.2 | 0.1 | no |
| `colour` | Fire ramp position | 0 | 1 | 0.1 | no |

`Min/max` picks a seeded value in the range. When `Step` is above zero the
value snaps to the step grid. `Step` mode walks `min + index * step`, capped at
`max`. Whole-number parameters round to whole numbers. A disabled axis is
left out of the row values and the rendered document.

## The preview list and the plan seed

`VariationPlan::rows()` makes the list. Row `i` has seed `plan.seed + i`, folder
`variation-01`, `variation-02`, … and name `Variation 01`, `Variation 02`, ….
The same plan and seed always give **byte-identical rows**:
`crates/openember-graph/src/variations.rs` serializes the same plan twice and
compares the JSON bytes. Changing the seed changes the seeded range values and
every row seed.

## Copy one variation into the running scene

Every preview row has a **Use** button with an Octicon copy icon. It applies
that row to the running document and records **one undo step**. `Ctrl+Z` puts
the exact previous document back. The plan itself is kept.

## Run batch through the render queue

**Run batch** adds one job to the render queue and starts it. The job writes:

```
<out>/<name>/
  source.ember            the document snapshot the batch ran
  variations.json         the batch manifest
  variation-01/
    variation-01_0000.png
    ...
    manifest.json         the normal exporter manifest for this variation
  variation-02/
    ...
```

The job card shows `… variations (batch)`. Progress covers every frame of
every variation. A batch job supports PNG sequence, PNG flipbook, MP4 and
PNG + MP4, the same formats as any other queue job. Pause, resume, cancel,
retry and the shared queue file work the same way.

### `variations.json`

The batch manifest has no timestamp and sorted keys, so the same seed and
output settings give byte-identical manifest bytes:

```json
{
  "version": 1,
  "seed": 42,
  "count": 2,
  "variations": [
    {
      "name": "Variation 01",
      "folder": "variation-01",
      "seed": 42,
      "parameter_values": {
        "frames": 2.0,
        "pressure_iterations": 8.0,
        "resolution": 64.0,
        "subgrid_strength": 0.0
      },
      "outputs": [
        {
          "path": "variation-01/variation-01_0000.png",
          "bytes": 429,
          "hash": "01417207be615a5e"
        },
        {
          "path": "variation-01/manifest.json",
          "bytes": 615,
          "hash": "0488737450e72eea"
        }
      ]
    }
  ]
}
```

Each output path is relative to the batch folder. `hash` is the FNV-1a 64
checksum of the file bytes as 16 hex characters, the same checksum the normal
exporter manifest uses. `parameter_values` holds the row values in the plan.
Every variation folder also has its own normal `manifest.json` with the full
export settings, file list and checksums.

## Determinism

The same seed gives:

- byte-identical preview rows and plan JSON;
- byte-identical variation folders, frame PNGs, per-variation manifests and
  `variations.json`.

The test `variations_run_writes_one_batch_with_manifest_and_byte_identical_output`
in `crates/openember-cli/tests/variations.rs` runs a two-row plan twice into
two folders and compares every file byte for byte. The render itself uses the
same CPU path for both runs. The test also checks the manifest fields: seed,
parameter values, output paths and hashes.

## CLI

Both commands come from the shared command table, so MCP exposes them too.

### `openember variations plan <scene>`

Prints the full seeded variation list without rendering.

```sh
openember variations plan plume.json \
  --seed 42 --count 5 \
  --params pressure_iterations=8:16:4:step,subgrid_strength=0:0.4:0.1 \
  --json
```

| Flag | Meaning |
| --- | --- |
| `--seed N` | Plan seed; default from the scene plan or 7 |
| `--count N` | Number of rows, 1 to 64 |
| `--params LIST` | Comma list of `key=min:max:step[:range\|step]`; replaces the plan axes and enables only those listed |
| `--out FILE` | Write the plan JSON to a file as well |
| `--json` | One JSON object with `seed`, `count` and `rows` |

For a `.ember` project the command reads `variation_plan` from the document
and applies the flags over it. For a Scene JSON file it starts from the window
defaults.

### `openember variations run <scene>`

Runs the plan through the shared render queue as one batch job.

```sh
openember variations run plume.json \
  --out variations --name plume --format png \
  --resolution 160x90 --frames 2 --seed 42 --count 2 \
  --params pressure_iterations=8:12:4:step,subgrid_strength=0:0.2:0.1 \
  --json
```

| Flag | Meaning |
| --- | --- |
| `--out DIR` | Parent output folder; writes `<out>/<name>/variations.json` |
| `--name NAME` | Batch folder and file stem |
| `--format F` | `png`, `flipbook`, `mp4` or `animation` |
| `--resolution WxH` | Frame size |
| `--frames N` | Frames per variation unless the plan varies `frames` |
| `--seed`, `--count`, `--params` | Same as `variations plan` |
| `--queue FILE` | Add the batch job to this queue file; a temporary queue is used when omitted |
| `--json` | JSON result with `folder`, `manifest`, `variations`, `files` and `variation_manifest` |

The result JSON includes the batch manifest value, the concrete rows and the
written file list. The CLI result returns non-zero if the batch fails.

## MCP

The MCP server generates one tool per command table entry. The tools are named
`variations plan` and `variations run`, with the same arguments and flags as
the CLI. See `openember-mcp` `tools/list`.

## MCP and CLI parity notes

- Paths in both commands stay inside the MCP working folder; the MCP server
  checks every path argument and path flag.
- `--params` is parsed before the plan is normalized, so disabled axes never
  come back on through normalization.
- `.ember` batch runs apply the row to the project document and render with
  the headless project renderer. Scene JSON batch runs apply solver and look
  fields to the scene and use the command-line solver.
