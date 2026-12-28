# Headless render farm

`render` turns an `.ember` project into frames with no window. It loads the
project, compiles the node graph, simulates from frame 0 with the project's
fixed `1 / frame_rate` step, and writes one file per requested frame. It uses a
headless GPU device when one exists and falls back to a CPU path when no
adapter is found.

The command is in `openember-cli`. The app binary forwards every
`openember-cli` command and prints the same help with `--help`, so both forms
below work after install:

```sh
openember render --project x.ember --frame 0..120 --out frames --format png
openember-cli render --project x.ember --frame 0..120 --out frames --format png
```

`openember-cli` is the reference binary for a farm because it has no window
dependencies. From a source checkout:

```sh
cargo run --release -p openember-cli -- render --project x.ember \
  --sequence seq.json --out frames --format png
```

## Direct render

```sh
# One frame range, default PNG output at the project export size.
openember-cli render --project plume.ember --frame 0..120 --out frames --format png

# A sequencer file supplies frames, resolution, camera keys and names.
openember-cli render --project plume.ember --sequence seq.json --out frames --format png

# VDB writes density and temperature; EXR writes linear RGBA (16 or 32 bit).
openember-cli render --project plume.ember --frame 0..120 --out vdb --format vdb
openember-cli render --project plume.ember --frame 0..120 --out exr --format exr --bit-depth 16
```

Flags:

- `--project <x.ember>`: project file to load. A bare graph document also loads.
- `--sequence <seq.json>`: sequencer file. See the format below.
- `--frame <range>`: inclusive range such as `0..120`, a single frame `5`, or
  a comma list of ranges and frames such as `0..39,120..159`. Frames are
  sorted and duplicates are removed. It overrides frames in a sequence or job.
- `--out <dir>`: output folder. It is created when missing. Required unless a
  job file supplies `out`.
- `--format png|exr|vdb`: output format, default `png`.
- `--resolution <W>x<H>`: image size for PNG and EXR. It overrides the project
  export size and the sequence resolution.
- `--bit-depth 16|32`: bits per channel for EXR, default 32.
- `--samples <n>`: accumulated samples per PNG or EXR frame on the GPU
  renderer, default 8. The CPU fallback draws one front projection with
  particle sprites.
- `--res <n>`: simulation grid size along one axis, 1 to 1024. It is also the
  VDB grid. The default is the Render node `render_resolution` (256 unless the
  project changes it), **not** the Simulation node's grid, so a project can
  preview at 128³ and publish at 256³. VDB output holds at most 512³; a larger
  grid stops with an error before the simulation starts. On the CPU fallback
  the grid is capped at 32³.
- `--name <text>`: the `{name}` part of the output file names. The default is
  the job name, sequence name, project export name, document name, then
  `frame`. It is **not** the `.ember` file name: two copies of one project
  write the same file names, so give each variant its own `--name` or `--out`.
  The name is literal text without `{` or `}`, and the pattern must contain
  `{name}`; otherwise the run stops with an error.
- `--job <job.json>`: read a job file. Explicit CLI flags override its fields.
- `--json`: print one JSON result object on stdout. Progress lines then go to
  stderr; in text mode progress lines go to stdout.

Exit code is `0` when every requested frame was written. Bad input (unknown
format, reversed frame range, missing project, broken JSON) exits with code
`1` and one `error:` line on stderr. With `--json` the error is instead one
JSON object on stdout, with `ok` false and an `error` that has a `code` and a
`message`. A bad `--format` or range fails before
any simulation starts.

Each frame prints one progress line, for example:

```text
frame 0/120 png 512x288 25712 bytes 6031 ms
frame 1/120 png 512x288 25912 bytes 4120 ms
done: 121 frame(s) in 602000 ms on gpu
```

## Job files

A job file is one JSON object. It describes one run:

```json
{
  "project": "../shots/plume.ember",
  "sequence": "seq.json",
  "frame": "0..39",
  "out": "frames/shard_000",
  "format": "png",
  "resolution": "320x180",
  "bit_depth": 32,
  "samples": 8,
  "name": "plume",
  "pattern": "plume_{frame:04}.{ext}",
  "camera": [
    { "frame": 0, "yaw": 0.0, "pitch": 0.0, "zoom": 1.0 }
  ]
}
```

- `project` is required. `sequence` is optional.
- `frame` is a range string (`0..120`, comma lists allowed) or `frames` is an
  array of frame numbers. An explicit `--frame` on the command line wins.
- `out` is the output folder. It is relative to the job file's folder.
- `format` is `png`, `exr` or `vdb`.
- `resolution` is `WIDTHxHEIGHT` or `[width, height]`.
- `bit_depth`, `samples`, `name`, `pattern` and `camera` are
  optional. A `name` or `pattern` that leaves the output folder is refused,
  also through a link inside that folder. `--out` itself may be a link. An
  absolute path, a `..` part and a part that ends in a dot or a space are always
  refused, even if the file would land inside the folder.
- Relative paths in a job file (`project`, `sequence`, `out`) resolve against
  the folder that holds the job file, not the current directory. A CLI flag
  path resolves against the current directory.

## Sequencer file

```json
{
  "name": "plume",
  "frames": [0, 1, 2],
  "resolution": "160x90",
  "camera": [
    { "frame": 0, "yaw": 0.0, "pitch": 0.0, "zoom": 1.0 },
    { "frame": 1, "yaw": 0.1, "pitch": 0.05, "zoom": 1.05 },
    { "frame": 2, "yaw": 0.2, "pitch": 0.10, "zoom": 1.10 }
  ],
  "output": {
    "name": "farm",
    "pattern": "farm_{frame:04}.{ext}"
  }
}
```

- `frames` is an array of frame numbers, or a string range like `"0..120"`
  (inclusive, comma lists allowed).
- `resolution` is `WIDTHxHEIGHT` or `[width, height]`. Missing means the
  project export size.
- `camera` is an optional list of keys, one per frame or sparse. `yaw` and
  `pitch` are radians and `zoom` is the camera distance multiplier; missing
  fields take the project camera (`render.yaw`, `render.pitch`,
  `render.zoom`). Between two keys values interpolate linearly; before the
  first and after the last key the nearest key holds. A `camera` list in a job
  overrides one in the sequence and the project camera. The offscreen renderer
  applies yaw, pitch and zoom through the same orbit and zoom controls as the
  viewport.
- `output` is an object with `name` and `pattern`, or a string pattern.
  `name` and `pattern` can also appear at the top level.
- `output.pattern` understands `{name}`, `{ext}`, `{frame}` and `{frame:0N}`
  (zero-padded to N digits). Without `{ext}`, the format extension is added.
  The default pattern is `{name}_{frame:04}.{ext}`. `--name` wins; without it the name is the
  job name, sequence name, project export name, document name, then `frame`.
- `bit_depth` and `samples` may be set in the sequence like in a job file.

Frame numbers are inclusive. Frame `N` is the state after simulation steps
`0..=N` (frame 0 is the first simulated frame, not an empty volume). All
requested frames come from one run: the simulation steps forward from 0 to
the highest requested frame and only the requested frames are written. A
second run of the same job starts again from an empty volume and produces the
same frames.

## Determinism

Deterministic on the same machine, backend and driver:

- The simulation step is fixed at `1 / frame_rate` from the project's
  Simulation node; there is no wall-clock time and no random source at run
  time. Emitter particle seeds and turbulence seeds come from the project.
- The frame list is sorted and de-duplicated, and output names are a pure
  function of the pattern and frame number. No timestamp or temporary path is
  written into a PNG or EXR file.
- PNG bytes are byte-for-byte identical for the same project, sequence, format
  and render resolution on the same backend. The test
  `crates/openember-cli/tests/render_farm.rs` renders three frames twice and
  compares every PNG byte for byte.
- The CPU fallback is single-threaded in its solver path and deterministic.
  It simulates at up to 32³ and renders the front projection with particle
  sprites drawn as soft puffs. It applies emitters, particles, bursts, masks,
  colliders and every graph Volume Force each substep through the shared
  `openember_graph::volume_forces` port (the same rules as the GPU solver's
  force pass). The GPU look renderer (tone mapping, bloom, Scene-node lights,
  camera placement/FOV) still needs a GPU adapter or software Vulkan; camera
  yaw and pitch do not change the CPU front projection.

Not deterministic across machines:

- Different GPU vendors, drivers, or software vs hardware Vulkan can differ by
  a few low bits in PNG or EXR pixels because floating-point rounding and
  texture filtering order differ. A farm should keep one backend per shot or
  accept per-machine variation.
- A project that reads external mesh or camera files renders what those files
  hold; changing a file between runs changes the output.
- Files written in parallel are independent, so folder listing order is not
  deterministic; file names and each file's bytes are.
- Changing the project, sequence, format, bit depth, resolution, sample count
  or renderer version is a new render.

## Running a farm

One job per shard. Give each shard a non-overlapping frame range and its own
output folder:

```sh
# Four shards of 121 frames: 0..120 split into 0..30, 31..60, 61..90, 91..120.
for start in 0 31 61 91; do
  end=$((start + 29)); [ "$start" = 91 ] && end=120
  openember-cli render --job "jobs/shot_${start}.json" > "logs/shot_${start}.log" 2>&1 &
done
wait
```

Each `jobs/shot_<start>.json` names the same project and sequence, sets its
own `frame` range and sets `out` to `frames/shard_<start>`. Every shard steps
the simulation from frame 0 up to its own frames, so shards do not depend on
each other and can run in any order or on any machine. Stepping from 0 and
discarding earlier frames is the cost of sharding without a snapshot file; a
shard that starts late does more solver work than one that starts early.

If all frames are wanted, one job can render the whole range and a farm queue
can hand each job file to a worker. Collect the frame files from all shard
folders into one sequence after the workers exit. A worker that exits with
code 1 wrote no further frames from that defect onward; logs show the last
frame line before the error.

A minimal farm manifest is a folder of job JSON files plus a launcher that
runs `openember-cli render --job <job>` for each and checks the exit code.
No window, display server or GPU window is opened. `OPENEMBER_CPU=1` forces
the CPU fallback for a worker with no adapter.

## Scene-node look, camera FOV and sprites (v0.52.0)

On the GPU path the farm now uses the same `look_map` and `scene_map` code as
the desktop viewport and export: the Render node look plus every Scene node
wired into it (Point, Directional, Ambient, Spot and Volume lights, Camera,
Camera Look At, Tone Curve, Skybox, Ground, Volume Shade and the volume
processing chain). A non-default Render or Camera FOV, camera placement and
backplate reach the offscreen renderer instead of the old fixed 42° lens. An
enabled Camera node supplies its FOV even at the default position; placement
(eye position and target) engages when its position is away from the box
centre. Particle emitters draw the same camera-facing `SpriteInstance` list
the viewport and export use, with their forces, colliders, box bounds and
emitter look. The CPU fallback draws the same sprite list over its front view
and applies graph Volume Forces each substep; it does not apply Scene-node
look or camera settings. Camera orbit/zoom keys still drive the offscreen
orbit. A project timeline `camera.position` or `camera.target` key applies on
each frame that has one; a non-zero position key replaces the sequence orbit
for the eye, while target-only keys change the aim point and the sequence
orbit still sets the eye. A sequence camera key list turns off the saved
camera placement for that shot, as before, unless the timeline has those
keys.


## Launch clip: 10 seconds at 1080p60

The desktop binary also has the headless exporter, so one command renders a
frame range at 1920x1080 and 60 frames a second and writes one H.264 MP4
through `ffmpeg`:

```sh
./target/release/openember --export mp4 \
  --project assets/samples/campfire-night.ember \
  --out assets/exports/launch_clip.mp4 \
  --start 0 --end 599 --fps 60 --size 1920x1080
```

- Frames 0 to 599 inclusive are 600 frames, 10 seconds at 60 fps. The result is
  `assets/exports/launch_clip/launch_clip.mp4` plus `manifest.json` beside it.
- `--project` loads the `.ember` file (graph, saved camera and timeline).
  `--preset <name>` starts from any library preset instead.
- `--quality high` (the default) renders 24 accumulated samples a frame;
  `--quality low` renders 8 samples for a faster preview. Use the same
  `--out`, `--start`, `--end`, `--fps` and `--size` flags.
- This path uses the GPU renderer. It needs a working wgpu device and
  `ffmpeg` on the `PATH`. Without `ffmpeg` it prints
  `openember: mp4 export needs ffmpeg; install it and try again` before
  rendering and writes nothing.
- A 600-frame 1080p clip with a real `ffmpeg` has not been rendered on the
  software-Vulkan cloud VM. The command was checked there with a two-frame
  64x36 run at a 32 grid and a stand-in `ffmpeg` script, which proved the
  project load, the flags, the frame pipe and the output path.
