# Timeline, camera animation and animated capture (0.36.0)

OpenEmber 0.36.0 makes the timeline a working animation tool: every numeric and
vector parameter can be keyed, the camera has position, target and field of view
tracks plus a one-click turntable, playback drives the live viewport, and the
render queue writes an animated job as one PNG per frame plus an MP4.

## Keyframes

Keys live in `Document::timeline` (the `timeline` block of an `.ember` file):

```json
{
  "start": 0,
  "end": 119,
  "fps": 60,
  "looping": true,
  "keys": [
    { "path": "sim.buoyancy", "frame": 0, "value": 0.4, "interpolation": "smooth" },
    { "path": "sim.buoyancy", "frame": 40, "value": 3.2 },
    { "path": "camera.position.0", "frame": 0, "value": 0.0 },
    { "path": "camera.position.1", "frame": 0, "value": 0.4 },
    { "path": "camera.position.2", "frame": 0, "value": 3.0 }
  ]
}
```

- **Scalar tracks** store one value per frame for any keyable path: `sim.*`,
  `render.*`, `emitter.*`, `particle.*`, `force.*`, `collider.*`,
  `blur.radius`, `light.intensity`, shape placement and gain.
- **Vector tracks** are three component tracks (`<path>.0`, `<path>.1`,
  `<path>.2`). `Timeline::set_vector`, `value_vector` and `remove_vector` read
  and write them as one `[f32; 3]`. Any vector parameter can be keyed this way;
  the camera uses `camera.position` and `camera.target`.
- **Interpolation**: `linear`, `smooth` (smoothstep ease) and `step` (hold).
  Each key decides how it reaches the next key. Before the first key and after
  the last key the nearest value holds.
- **Camera tracks**: `camera.position` (metres from the box centre),
  `camera.target` (metres from the box centre) and `camera.fov` (degrees). The
  live viewport, the viewport renderer and the headless export sample the same
  values, so what plays in the window is what renders.
- **Playback**: play, pause, scrub and loop use the timeline range. Keys are
  applied on every step, so playback drives the live viewport, the solver and
  the look together.

## Timeline panel

The timeline is one Primer panel with light and dark tokens, above the status
row and below the workspace. It has:

- a transport row with real Octicons (start, step back, play/pause, step
  forward, end), the loop toggle, the clock (current frame, current time,
  duration, frame count and fps), **Curves** and **Turntable**;
- a parameter tree with collapsible groups (Camera first, then each node with
  keyable paths); each group shows its key count;
- one lane per parameter with its keys drawn as diamonds, a faint frame grid,
  a count of keys and an add/remove key button on every row;
- a ruler in frames or seconds (Shift+F switches) and a blue playhead that
  spans every lane and the ruler;
- click or drag any lane or the ruler to seek. The key list beside the curve
  editor follows the same pixel-per-frame scale.

The add-key button on a row adds a key at the playhead with the value the
parameter has now (or the interpolated value when the row is already keyed).
The same button removes the key when one already sits on that frame.

## Camera animation and turntable

Key `camera.position`, `camera.target` and `camera.fov` from the Camera group
in the timeline or with the CLI. The viewport switches to the keyed camera pose
while it plays and returns to the saved orbit when those tracks have no keys.

**Turntable** is one click in the timeline panel's transport row or the
viewport camera bar. It reads the current camera pose, clears old
`camera.position` keys, writes `camera.target` keys when none exist, and adds
evenly spaced `camera.position` keys from `timeline.start` to `timeline.end`
(up to 24 segments, first and last poses identical) that make one full 360°
orbit around the target's vertical axis. Playback loops seamlessly and the
export renders the same orbit.

## Animated render and queue

The render queue adds a job format **PNG + MP4** (`queue add --format
animation`, or the fourth format button in the Add job form):

- renders the job range with the same worker, pause/resume/cancel/retry and
  progress bar as stills;
- writes one PNG per frame under `<out>/<name>/` named
  `<name>_0000.png`, `<name>_0001.png`, ... plus `manifest.json`;
- writes `<out>/<name>/<name>.mp4` (H.264, `yuv420p`) through `ffmpeg` when
  `ffmpeg` is on `PATH` and reports the MP4 in the job's output files;
- when `ffmpeg` is missing, finishes the PNG sequence and manifest cleanly,
  marks the MP4 as skipped (`mp4_skipped` in the manifest and CLI JSON, and a
  note on the job card) instead of failing.

Existing formats `png`, `flipbook` and `mp4` keep working as before. The Export
window also lists the format as **PNG sequence + MP4**.

## CLI and MCP

All three commands are in the shared command table, so the MCP server exposes
the same names as tools with the same arguments and both print `--json`.

```sh
openember-cli key set campfire.ember sim.buoyancy 0 0.6 --interp smooth --json
openember-cli key set campfire.ember camera.position 0 "0,0.4,3.0" --json
openember-cli key set campfire.ember camera.position 119 "0,0.4,3.0" --interp linear --json
openember-cli key set campfire.ember camera.fov 119 60 --json
openember-cli key list campfire.ember --json
openember-cli key list campfire.ember --track camera.position --json
```

`key set <project> <path> <frame> <value> [--interp linear|smooth|step]` edits
the `.ember` project in place and returns the key and timeline summary. A
vector path takes `x,y,z` and writes all three components; any other path can
also take a triple. `key list <project> [--track <path>]` returns the range,
fps, looping flag, keyed paths and keys.

An animation job file names the project (relative to the job file), output
folder, name, frame range, resolution and fps:

```json
{
  "project": "campfire.ember",
  "out": "exports",
  "name": "campfire_turntable",
  "start": 0,
  "end": 47,
  "resolution": "640x360",
  "fps": 24
}
```

```sh
openember-cli render animation clip.json --json
```

The command runs the shared queue runner and returns the job, output folder,
frame range, output files, `mp4`, `mp4_skipped` and `ffmpeg` availability.
`--project`, `--out`, `--resolution` and `--fps` override the job file.

## Determinism

The timeline samples purely from the project and frame number. The headless
exporter uses a fixed step (`1 / frame_rate`), a seeded start and no wall-clock
input, so the same project and timeline on the same machine and backend give
byte-identical PNG frames. Two tests prove the two required properties:

- `crates/openember-graph/tests/timeline_keys.rs`:
  `keyframed_values_match_the_sample_at_every_key_time` checks every scalar key
  and both camera vector key times against the timeline samples.
- `crates/openember-app/src/export_source_tests.rs`:
  `animated_frames_are_byte_identical_on_a_second_run` exports four frames of a
  keyed, camera-animated plume twice and compares every PNG byte for byte.

## What is checked headless, and what still needs a display or hardware GPU

Checked headless on this host with Mesa lavapipe 25.2.8 software Vulkan: key
sampling, camera key application, the timeline panel light/dark UI captures,
the animation queue run (PNG sequence, MP4 when ffmpeg is present and clean
skip when `PATH` has no ffmpeg), the CLI/MCP commands and byte-identical repeat
frames. The desktop window, mouse dragging, real-time playback feel and
hardware-GPU frame rate are not checked on a physical display or hardware GPU
here; they need a real display and a hardware Vulkan adapter.
