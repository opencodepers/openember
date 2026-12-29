# Using OpenEmber from an agent

`openember-cli` makes smoke, tunes it and exports it with no window, no mouse
and no GPU requirement. It works over SSH. Every command prints JSON when you
pass `--json`, and never asks a question.

## Setup

```sh
cargo build --release -p openember-cli
./target/release/openember-cli doctor --json
```

To install it on the PATH:

```sh
cargo install --path crates/openember-cli
```

No display is needed. If no GPU adapter is found, the CLI says so and uses the
CPU solver at 32³ or less. Set `OPENEMBER_CPU=1` to choose the CPU path on a
machine that also has a GPU; this is also how CI exercises the fallback.

## The command table

The one source is `openember_core::COMMANDS`, a `&[CommandSpec]`:

```rust
CommandSpec {
    name: "export vdb",
    summary: "Simulate a scene and write density and temperature to one OpenVDB file.",
    args: &[ArgSpec { name, kind, required, variadic, default, help }],
    flags: &[FlagSpec { name: "--out", kind: Some(ArgKind::Path), default: Some("plume.vdb"), help }],
}
```

- `name`: the exact command, with spaces for subcommands (`export vdb`).
- `summary`: one line written for a language model.
- `args`: positional values in order, with `ArgKind` (`Path`, `Text`, `UInt`,
  `Size`, `Range`, `Name`), whether each is required, whether it repeats, its
  default and a help line.
- `flags`: every `--flag`, its value type (`None` means a boolean switch), its
  default and a help line.
- `PARAMETERS`: the 23 scene fields that `params` lists and `set` accepts, each
  with name, type (`f32`, `u32`, `bool`, `[f32; 3]`, `render f32`), default and
  help.

`openember_core::help_text()` renders the whole table as text. The CLI parser
and `--help` use this table; they do not keep a second copy. `MAX_VOXELS` is
2,097,152 (128³).

The `key` command (0.36.0) sets and lists animation keys on an `.ember`
project: `key set <project> <path> <frame> <value> [--interp linear|smooth|step]
[--json]` and `key list <project> [--track path] [--json]`. Vector paths take
`x,y,z`. `render animation <job.json> [--project --out --resolution --fps]
[--json]` runs an animated queue job (PNG frames plus MP4 or a clean skip) from
a job file. See [TIMELINE.md](TIMELINE.md).

The `render settings` command (0.37.0) reads or sets the render quality fields
of an `.ember` project: `render settings <project> [field=value ...] [--json]
[--out path]`. It covers `exposure`, `gamma`, `tonemap`, `bloom_strength`,
`bloom_threshold`, `bloom_radius`, `shadows`, `shadow_strength`, `self_shadow`,
`self_shadow_strength`, `shadow_steps`, `self_shadow_steps`, `scattering`,
`scatter_amount`, `motion_blur`, `motion_shutter`, `motion_samples`, and
`volume_light.enabled|kind|color|intensity|position|direction|falloff|angle|shadow_density`.
The first `volume_light.*` assignment adds and wires a Volumetric Light node.
`render` and `render animation` use the saved fields. See [RENDER.md](RENDER.md).

The `render` command is the headless farm path. It takes `--project`,
`--frame 0..120`, `--sequence`, `--job`, `--out`, `--format png|exr|vdb`,
`--resolution`, `--bit-depth` and `--samples`. It prints one progress line per
frame and exits 0 on success or 1 on bad input. The sequencer and job formats
are in [FORMATS.md](FORMATS.md); farm sharding and determinism are in
[RENDER-FARM.md](RENDER-FARM.md).

The `blender` command turns an `.ember` project into a Blender package in one
step. It takes `<project>`, `--out <folder>` (default `blender_bridge`),
`--frame 0..120` or `--frame 0-120` (default: the project export window) and
`--res N` (VDB grid size along one axis, default: the Render node
`render_resolution`). It writes `vdb/` (the VDB sequence, from the same render
path as `render --format vdb`), `openember_to_blender.py` and
`blender_bridge.json`. Run the script in Blender with
`blender --python openember_to_blender.py`. Details are in
[BLENDER-BRIDGE.md](BLENDER-BRIDGE.md).

The `queue` command is the persistent render queue, and the app's Render queue
window (Edit → Render queue…) reads the same job file. Jobs hold a scene (an
`.ember` project or a Scene JSON file), a format, an output folder, a name, an
inclusive frame range, a pixel size and an fps; the grid size is `--res` for
Scene JSON jobs and the Render node resolution for `.ember` jobs.

```sh
openember-cli queue add scene.json --format png --start 0 --end 47 \
  --out renders --name plume_turn --resolution 640x360 --res 32 \
  --queue ~/.local/share/openember/queue.json --json
openember-cli queue list --queue ~/.local/share/openember/queue.json --json
openember-cli queue start --queue ~/.local/share/openember/queue.json --json
openember-cli queue status --id 1 --queue ~/.local/share/openember/queue.json --json
openember-cli queue cancel --id 1 --queue ~/.local/share/openember/queue.json --json
```

- Formats: `png` writes `<name>_0000.png` … plus `manifest.json`; `flipbook`
  writes one PNG atlas, its `.json` sidecar and `manifest.json`; `mp4` writes
  `<name>.mp4` through ffmpeg plus `manifest.json`; `animation` (0.36.0) writes
  one PNG per frame plus `<name>.mp4` when ffmpeg is present and records
  `mp4_skipped` when ffmpeg is missing. Files land in `<out>/<name>/`.
- `queue add [scene] [--format png|flipbook|mp4|animation] [--start N] [--end N]
  [--out folder] [--name name] [--resolution WxH] [--fps N] [--res N]
  [--queue file] [--json]` adds a job in status `queued` and prints its id.
- `queue start [--id N] [--queue file] [--json]` runs every queued or paused
  job headlessly, one at a time, and exits 1 with `job_failed` and the failing
  frame when a job fails. A cancel marker stops a running job at the next
  frame. Jobs write their progress (current frame, frames done, elapsed,
  remaining) to the job file after every frame.
- `queue list` prints every job and the counts; `queue status [--id N]` reads
  progress for one job or all jobs; `queue cancel [--id N]` cancels one job or
  every open job.
- The job file defaults to `$OPENEMBER_QUEUE_FILE`, then
  `$XDG_DATA_HOME/openember/queue.json`, then
  `~/.local/share/openember/queue.json`. A job that was `running` when the app
  or CLI stopped loads as `paused` with an "interrupted" note, so it can be
  resumed or retried.
  The process that runs a job holds a lock on `queue.json.run-<id>`, so other
  processes see it as `running` and `queue cancel` can stop it. These small
  files stay beside the queue file.

The project commands work without a window and share the app's library lookup
and recent list. `preset load <name> [--out file.ember] [--json]` finds a
built-in preset, sample scene or shipped example by id, title, file stem or
slug (case does not matter), opens it through the same library call the card
uses, saves it as `.ember`, adds it to recents and prints the id, title,
source, path and byte size. `open <path> [--json]` reads a `.ember` project or
`.json` scene (the project envelope is tried first), prints its name, kind,
node count and byte size and touches recents. `save <path> [--out path]
[--json]` writes the project or scene in place or to another path; the
extension picks the form. `recent list [--json]` prints name, path, kind, size
and modified date, newest first. The recent list lives in
`$XDG_DATA_HOME/openember/recents.json` (else `~/.local/share/openember`).

```sh
openember-cli preset load "Campfire Night" --out campfire.ember --json
openember-cli open campfire.ember --json
openember-cli save campfire.ember --out campfire.json --json
openember-cli recent list --json
```

The `vdb` command reads and writes OpenVDB without simulating:
`openember-cli vdb read <file.vdb> [--out volume.json] [--json]` decodes the
float `density` and `temperature` grids and prints their metadata and
statistics; `openember-cli vdb write <volume.json> --out <file.vdb> [--json]`
writes both fields back. Volume JSON is `{size, cell_size, density,
temperature}` in x-major order. Details and honest coverage limits are in
[VDB.md](VDB.md).

The `emitters` command lists the Emitter and Particle Emitter nodes of an
`.ember` project and edits their blend weights: `openember-cli emitters
project.ember Flame=0.25 Embers=0.75 [--out copy.ember] [--json]`. Several
emitters on one Simulation mix in proportion to their weights (0 to 1, default
1.0); see [EMITTERS.md](EMITTERS.md).

The `node` command reads and edits any parameter of any node in an `.ember`
project: `openember-cli node list <project> [--json]` lists every node with its
type and parameter count; `node get <project> <node|#id> <path> [--json]` reads
one parameter; `node set <project> <node|#id> <path>=<value> [...] [--out copy.ember] [--json]`
sets one or more parameters by their dotted JSON path and saves the project
after the whole node deserializes cleanly. `<value>` is read as JSON when it
parses (numbers, true/false, arrays like `[0.1,0.2,0.3]`) and as a string
otherwise; unknown keys and wrong types are refused and the file is left
untouched. For example `node set project.ember "Volume Shade" ao_intensity=0.4`
or `node set project.ember Camera backplate=true backplate_top=[0.1,0.2,0.3]`.
Every new 0.30.0 parameter (Volume Shade's eight tabs, Camera Position/Target
and Backplate, Emitter Pressure/Pressure falloff/Show shape/Visual scale/Display
color) is reachable this way, and the MCP server exposes the same command as
its `node` tool.

The render tiers are 128³ for the live viewport, 256³ as the default still and
headless render tier in the Render node (`render_resolution`), and 512³/768³
when the device memory allows. Headless stills accumulate 8 samples by default
(`--samples` accepts 1 to 1024), with blue-noise camera and light jitter in
linear HDR and a 5-tap edge-aware filter. The look block is 372 floats covering
the studio stage, soot material, rim, shear and 4D detail. A voxel count above
`MAX_VOXELS` (128³) needs `--allow-large` for the 256³/512³ render tier.

## Device benchmark JSON

`openember-cli benchmark --device --json` reports the exact device it timed so
a hardware run can be pasted into docs unchanged. Extra fields beyond the base
benchmark object:

- `adapter`: `{name, vendor, device, driver, driver_info, backend, device_type}`
  from the wgpu adapter.
- `adapter_name`, `driver`, `driver_info`, `graphics_backend`, `device_type`:
  the same values at the top level for easy reading.
- `host`: the machine name, from `HOSTNAME`, `COMPUTERNAME` or
  `/proc/sys/kernel/hostname`.
- `substeps`, `adaptive_substeps`, `device_only`: the run configuration.
- `hardware_gpu`: `false` for a CPU adapter such as llvmpipe, `true` for a
  hardware GPU.

`docs/PERFORMANCE.md` states plainly that no hardware GPU number is claimed
until such a run exists.

## Output contract

Success, exit 0:

```json
{"version":1,"command":"run","ok":true,"frames":120,"res":32,
 "backend":"cpu","fallback":true,
 "note":"no GPU adapter ...; CPU solver at 32^3","frame_bytes":225354}
```

Failure, exit 1, on **stdout** in JSON mode:

```json
{"version":1,"command":"export vdb","ok":false,
 "error":{"code":"io","message":"cannot read missing.json: No such file or directory"}}
```

Codes: `usage`, `io`, `scene`, `version`, `budget`, `unknown_preset`, `sim`,
`export`, `vdb`, `gpu`. In text mode an error goes to stderr. The process never
prompts and never waits for input.

A voxel count above `MAX_VOXELS` fails with code `budget` unless `--allow-large`
is passed. A CPU fallback caps the requested resolution at 32³ and says so in
`note` and in the text line. `render still` uses the GPU raymarcher when an
adapter is available; otherwise it writes a front-view CPU image and sets
`renderer` to `cpu-projection` with a `render_note`.

## The cold-start job

```sh
openember-cli new scene.json --json
openember-cli set scene.json buoyancy=2.4 vorticity=0.8 --json
openember-cli run scene.json --frames 120 --out frames/ --json
openember-cli export vdb scene.json --out plume.vdb --frames 120 --json
openember-cli vdb read examples/plume.vdb --out plume-volume.json --json
openember-cli vdb write plume-volume.json --out copy.vdb --json
openember-cli export flipbook scene.json --range 1-120 --out flip/ --json
openember-cli render still scene.json --frame 60 --out still.png --size 1920x1080 --json
openember-cli blender project.ember --out package --frame 0-120 --json
openember-cli emitters project.ember Flame=0.25 Embers=0.75 --json
openember-cli params --json
openember-cli preset list --json
openember-cli preset apply candle --out candle.json --json
openember-cli benchmark --res 32 --json
openember-cli doctor --json
```

- `new` writes a version 1 scene with the chosen preset's real values.
- `run` writes `frame_0001.png` … and a 4x4 `sheet.png`; frames have alpha
  from density and use the front view (x across, y up, max through z).
- `set` edits the scene file in place and saves it. Keys are the names from
  `params`; vectors use `x,y,z`, for example `gravity=0,-9.81,0`.
- `export vdb` writes float `density` and `temperature` grids.
- `vdb read` and `vdb write` decode and write real OpenVDB files directly;
  the sample `examples/plume.vdb` round-trips through them.
- `export flipbook` uses an inclusive range.
- The scene file stores parameters and look, not resolution; pass `--res` per
  command. The default is 32.

Presets are embedded in the binary, so `preset apply` works outside the repo
checkout. Scene files are version 1; a wrong version fails with code `version`.

## MCP server

`openember-mcp` speaks the Model Context Protocol revision **2025-06-18** over
stdio, with newline-delimited JSON-RPC 2.0. Build it with
`cargo build --release -p openember-mcp`.

Claude Code:

```sh
claude mcp add openember -e OPENEMBER_CPU=1 -- /ABS/PATH/target/release/openember-mcp
```

Generic client config:

```json
{
  "mcpServers": {
    "openember": {
      "type": "stdio",
      "command": "/ABS/PATH/target/release/openember-mcp",
      "args": [],
      "env": { "OPENEMBER_CPU": "1" }
    }
  }
}
```

Start the server in the folder where files may be written. The working folder
is also the security boundary: any path that resolves outside it is refused.
The server supports `initialize`, `tools/list`, `tools/call`,
`resources/list`, `resources/read`, `prompts/list` and `prompts/get`.

- Tools: one per `COMMANDS` entry, with the same names (including spaces), the
  `summary` as the description, and the input schema built from the typed args
  and flags. The project tools are `open`, `save`, `recent list` and `preset load`, the animation tools are `key set`, `key list`, `render animation` and `render settings`, the same names as the CLI. The queue tools are `queue list` (list jobs), `queue add` (add a
  job), `queue start` (run queued jobs), `queue cancel` (cancel a job) and
  `queue status` (read progress), the same names as the CLI. A call is converted to table-order tokens and run through
  `openember_cli::execute`, the same parser and actions as the CLI. Results
  carry `version`, `ok`, `_meta.exitCode` and `structuredContent`; a failed
  tool has `isError: true` and the usual `error.code`.
- Resources: `openember://params` (schema from `PARAMETERS`, defaults from
  `SimParams` and `SceneRender`, current values), `openember://scene` (current
  scene), `openember://presets` and `openember://benchmark` (last numbers).
- Prompts: `make a plume` and `make an explosion in a box`, with optional
  `frames` and `resolution` arguments.
- Safety: no path outside the working folder, the 128³ voxel cap unless
  `allow-large`, no network and no telemetry. A queue file with a link beside it
  is refused. Without `queue`, the queue tools use the default job file of the
  user who runs the server, which may be outside the folder and shared with the
  app; set `$OPENEMBER_QUEUE_FILE` to choose another one.

Example prompts:

1. "Use the make a plume prompt with frames 120 at resolution 32. Then set
   buoyancy=2.4 and vorticity=0.8, export a VDB and render a 1920x1080 still."
2. "Use the make an explosion in a box prompt at resolution 48, run 60 frames,
   and render frame 30 at 1280x720."
3. "Read openember://params, set gravity=0,-9.81,0 and cooling=0.4, then run a
   benchmark at 32 and show me the last benchmark resource."

A tool error is not a protocol error: read `structuredContent.error.code`.
Do not retry `budget`, `usage` or `forbidden` without changing the call.
