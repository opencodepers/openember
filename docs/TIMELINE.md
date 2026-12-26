# Timeline, curves and animated capture (0.38.0)

OpenEmber 0.38.0 is the animation curves and timeline polish release. The
timeline keeps the 0.36.0 keyframes, camera tracks, turntable and PNG + MP4
animation queue, and adds a curve editor, an editable per-node key list,
snapping, a loop area, zoom and pan, key stepping, a fullscreen timeline panel,
Bezier interpolation and full CLI/MCP parity for every new control.

## Keyframes

Keys live in `Document::timeline` (the `timeline` block of an `.ember` file):

```json
{
  "start": 0,
  "end": 119,
  "fps": 60,
  "looping": true,
  "snap": true,
  "snap_step": 1,
  "loop_in": 15,
  "loop_out": 105,
  "keys": [
    { "path": "sim.buoyancy", "frame": 0, "value": 0.4, "interpolation": "smooth" },
    { "path": "sim.buoyancy", "frame": 30, "value": 3.2, "interpolation": "bezier",
      "handle_in": [-9.0, 0.15], "handle_out": [11.0, 0.9] },
    { "path": "camera.position", "frame": 0, "value": [0.0, 0.4, 3.0] }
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
- **Interpolation**: `linear`, `smooth` (smoothstep ease), `step` (hold) and
  `bezier`. Each key decides how it reaches the next key. Before the first key
  and after the last key the nearest value holds.
- **Bezier handles** are stored per key in `handle_in` and `handle_out` as
  `[frame offset, value offset]` from the key. `[0, 0]` means automatic: the
  curve builds smooth handles from the neighbouring keys. An explicit handle
  bends the curve. Evaluation uses a fixed 24-step bisection for the curve
  parameter, so the same input always gives the same number on every run.
- **Camera tracks**: `camera.position` (metres from the box centre),
  `camera.target` (metres from the box centre) and `camera.fov` (degrees). The
  live viewport, the viewport renderer and the headless export sample the same
  values, so what plays in the window is what renders.
- **Playback**: play, pause, scrub and loop use the timeline range. Keys are
  applied on every step, so playback drives the live viewport, the solver and
  the look together. When a loop area is set, playback wraps from the loop out
  frame back to the loop in frame.

## Timeline panel

The timeline is one Primer panel with light and dark tokens, above the status
row and below the workspace. It has two toolbar rows:

- **Transport row**: real Octicons for start, previous key, step back,
  play/pause, step forward, next key, end, the loop toggle, the clock (current
  frame, current time, duration, frame count and fps), **Curves**, **Turntable**
  and **Maximize** (fullscreen timeline panel; the same button restores it).
- **View row**: **Snap** (on by default), a **Snap step** field in frames
  (default 1), **Fit keys**, **Reset zoom**, zoom out, zoom in, pan left and
  pan right, **Loop in**, **Loop out**, the loop range read-out and a clear
  (`x`) button for the loop area.
- a parameter tree with collapsible groups (Camera first, then each node with
  keyable paths); each group shows its key count;
- one lane per parameter with its keys drawn as diamonds, a faint frame grid,
  a count of keys and an add/remove key button on every row;
- a ruler in frames or seconds (Shift+F switches) and a blue playhead that
  spans every lane and the ruler;
- click or drag any lane or the ruler to seek. With snap on, every seek, key
  drag, handle drag and loop mark drag lands on a frame multiple of the snap
  step.

### Snapping

Snap is on by default (`snap: true`, `snap_step: 1`). The snap step is an
optional whole number of frames. `Timeline::snap_frame` rounds a frame to the
nearest allowed frame; `Timeline::snap_step` returns the step. Turn snap off
for free sub-frame dragging. The ruler and lane scrub use the same snapping, so
clicking or dragging the playhead lands on a whole frame by default.

### Zoom, pan, fit and reset

The timeline and curve editor share one horizontal view (`TimelineUi::zoom`,
`pan`, `view_range`, `clamp_view`, `zoom_at`, `pan_by`). Ctrl+wheel over the
tracks zooms around the pointer; Shift+wheel or the wheel over the track pans.
**Fit keys** frames the first to the last key with a little air, **Reset zoom**
shows the whole timeline range again, and zoom -/+ and pan left/right are
buttons in the view row.

### Loop area

**Loop in** and **Loop out** set the playback loop range to the current frame,
or clear it when the same mark is pressed again or when `x` is pressed. The
loop area is shaded on the ruler and lanes, with draggable in and out marks.
The loop range read-out shows the frames. With looping on, playback wraps from
loop out to loop in; the buttons work in frames or seconds display.

### Key list per node

The **Curves** window (or the backtick key) opens the curve editor. Its left
pane is the editable key list for the node picked in the timeline tree; when no
node is picked it lists every animated path. Every key is one row:

- a frame field (`DragValue`) and a value field (`DragValue`), editable in
  place;
- an interpolation picker (`linear`, `smooth`, `step`, `bezier`);
- a jump button that moves the playhead to the key's frame and selects it in
  the curve editor;
- a delete (`x`) button that removes exactly that key.

Rows are grouped by parameter with the short parameter name (`Position X`,
`Position Y`, `Position Z` for vector components) and show where each key sits
on a strip that follows the timeline's zoom and pan. A table edit and a
single drag are one undo step, the same grouping as the rest of the app.

## Curve editor

The curve editor is a Primer window that sits below the timeline panel and
shares its light and dark tokens and horizontal zoom and pan. It shows:

- **One row per animated channel**: scalar paths and each component of a
  vector path, with the channel name, full path and value range;
- the sampled curve, a frame and value grid, a zero line when in range and the
  playhead;
- **keys draggable on X (time) and Y (value)**, with snapping;
- **Bezier handles**: round handles at the ends of each Bezier key segment.
  Drag a handle to change its frame and value offset; automatic handles show
  where the curve builder put them. Handles stay on their side of the key and
  inside the neighbouring key's frame;
- **a right-click menu** on any curve row: **Add key here** (at the pointer's
  frame and value), **Add key at playhead**, **Delete key** (the key under the
  pointer), **Set interpolation** with `linear`, `smooth`, `step` and `bezier`,
  **Reset Bezier handles** (back to automatic) and **Fit view**;
- Ctrl+wheel zoom and Shift+wheel pan, matching the timeline.

Every curve edit goes through the same document frame gesture as the timeline
(record on press, commit on release), so a drag of a key or handle is one
undo step, a menu click is one step, and Ctrl+Z / Ctrl+Y undo and redo the
curve, the key list and the timeline together. Curve changes mark the
simulation keys dirty and redraw the viewport in the same frame.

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

## Hotkeys

All keys live in `crates/openember-app/src/shortcuts.rs` and are listed in
[docs/HOTKEYS.md](HOTKEYS.md): Space play/pause, R reset, Z next frame, Left
previous key, Right next key, K add keyframe, L toggle loop, Shift+F switch
frames/seconds, Home/End start/end, backtick toggle the curve editor.

## CLI and MCP

Every command is in the shared command table, so the MCP server exposes the
same names as tools with the same arguments and both print `--json`. Existing
commands keep working; the table now has 33 commands.

```sh
# keys: set, edit, remove, list
openember-cli key set campfire.ember sim.buoyancy 0 0.6 --interp smooth --json
openember-cli key set campfire.ember sim.buoyancy 30 3.2 --interp bezier \
  --handle-in "-9,0.15" --handle-out "11,0.9" --json
openember-cli key edit campfire.ember sim.buoyancy 30 --new-frame 36 \
  --value 3.4 --interp bezier --handle-out "11,0.9" --json
openember-cli key remove campfire.ember sim.buoyancy 36 --json
openember-cli key list campfire.ember --json
openember-cli key list campfire.ember --track camera.position --json

# timeline: show and edit range, fps, loop, loop area, snap and time display
openember-cli timeline show campfire.ember --json
openember-cli timeline edit campfire.ember --loop-in 15 --loop-out 105 \
  --snap on --snap-step 5 --time-display seconds --json
openember-cli timeline edit campfire.ember --loop off --loop-in off --loop-out off --snap off --json
```

- **`key set`** takes `--interp linear|smooth|step|bezier`, `--handle-in` and
  `--handle-out` (`frame,value` offsets, `0,0` for automatic). A vector path
  takes `x,y,z` and writes all three components; any other path can also take a
  triple.
- **`key edit`** changes an existing key by path and frame: `--new-frame`,
  `--value`, `--interp`, `--handle-in`, `--handle-out`. A missing key returns
  the error code `missing_key`.
- **`key remove`** removes one key by path and frame and returns whether it was
  there; **`key list`** returns the keys with `handle_in` and `handle_out` and a
  `timeline` object with `snap`, `snap_step`, `loop_in`, `loop_out`,
  `loop_custom`, `time_display`, range, fps and looping.
- **`timeline show`** reads the timeline summary; **`timeline edit`** sets any
  of `--start`, `--end`, `--fps`, `--loop` (`on|off`), `--loop-in`,
  `--loop-out` (frame or `off`), `--snap` (`on|off`), `--snap-step` and
  `--time-display frames|seconds`. It needs at least one flag and refuses bad
  values with a usage error.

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

No render or simulation behaviour changed in 0.38.0. Curve editing only
changes the keys a project stores, and projects that do not use Bezier or the
new timeline fields sample exactly as before. The timeline samples purely from
the project and frame number. The headless exporter uses a fixed step, a seeded
start and no wall-clock input, so the same project and timeline on the same
machine and backend give byte-identical PNG frames.

- Golden look hash `0x48a7b2e9b41e16c4` and the full look hash
  `0xef27bc9c0005b1fe` are unchanged; the render tests in
  `crates/openember-render/tests/render_settings.rs` hold them.
- `crates/openember-graph/tests/timeline_keys.rs` checks every scalar key and
  both camera vector key times against the timeline samples.
- `crates/openember-graph/tests/timeline.rs` checks Bezier handles change the
  curve, evaluation is deterministic, snapping rounds to the step, and the loop
  area is stored and returned.
- `crates/openember-app/src/export_source_tests.rs`:
  `animated_frames_are_byte_identical_on_a_second_run` exports four frames of a
  keyed, camera-animated plume twice and compares every PNG byte for byte (GPU
  test, run explicitly with `OPENEMBER_GPU_TESTS=1`).
- `crates/openember-cli/tests/timeline.rs` checks `key edit`, `key remove`,
  `key list` handles, `timeline show`/`timeline edit` and the JSON fields.

## Curve zoom/pan and loop handles (web), desktop copy/paste, Burst keys and opencodepers-ui (0.41.0-web.1)

Web (core 0.41.0, tag `web-v0.41.0-web.1`): the curve editor zooms around the
pointer with the wheel (or Ctrl+wheel), pans with Shift+wheel or by dragging
empty plot space, offers Reset zoom and shows the visible frame window; the
timeline loop band is always drawn with two drag handles above the track that
snap to whole frames and make one undo step. Frame timing is reported as step,
upload and draw separately (software GL only, no GPU claim). Measured in the
local check (see `docs/measurements/0.41.0-web.1.md`): view 45–135 → wheel
54–126 (72 of 90 frames) → Shift+wheel 61.2–133.2 → drag → reset 45–135;
loop 60–100 → 85–100 → 85–110 → restored 60–100, band 221 px; 32³ software GL
step 9.25 ms, upload submit 0.38 ms, draw 173.62 ms, frame 183.2 ms; a render
with no new fields skips the upload (0 ms). The 140 ms in 0.40.0-web.1 was the
raymarch draw: SwiftShader defers the texture work into the draw flush, so the
upload submit is small. Moving the draw off the main thread needs a
worker-side OffscreenCanvas WebGL context and a rework of the probe, PNG
export and clip readback; not done.

Desktop: the curve editor copies the selected key with Ctrl+C and pastes it at
the playhead with Ctrl+V (value, interpolation, handles; snapped; replaces a
key on that frame), the row menu offers Copy key and Paste at frame N, plain
wheel zooms around the pointer, Shapes: Burst gains keyed `burst.fuel`,
`burst.heat` and `burst.weight` (BurstParams.weight default 1.0, compiled into
the emitter weight) matching the WASM solver's Particle/Burst parameters, and
the egui widget theme is adopted from opencodepers-ui v0.1.0 (commit
`7e8cac6fc7a433adb739ce981c0d655e93c001e4`) with OpenEmber tokens and fonts.

## Browser curve keys, menu and Particle / Burst keys (0.40.0-web.1)

The browser build (core 0.40.0, tag `web-v0.40.0-web.1`) adds key copy/paste
(Copy/Paste buttons, Ctrl+C / Ctrl+V, right-click menu) with an in-page
clipboard for one key (value, interpolation, `handle_in` / `handle_out`),
pasting at the playhead on the selected parameter and replacing a key already
on that frame as one undo step; a right-click menu on the curve canvas (Copy
key, Paste at frame N, Delete key, Linear/Smooth/Bezier/Step with a check mark
on the current interpolation; empty rows offer Paste and disable key actions;
Escape closes it); a **Particle / Burst** timeline scope with `particle.fuel`,
`particle.rate`, `particle.heat`, `particle.weight`, `burst.fuel`,
`burst.heat`, `burst.weight`, applied by the WASM solver (`EmitterKind`,
`apply_emitter_keys` writes the injected source fields for Particle Emitter
and Burst nodes). Measured: Paste at frame 80 replaced 3.0 linear with 2.6
bezier (`handle_out` [13.75, 0.273]) and undo restored it; menu Linear on 60,
menu Delete → keys 45/80/110, undo → 45/60/80/110; 2 frames from reset at 32³:
density 84.88 base, `particle.fuel` 0 → 20.41, `burst.fuel` 0 → 64.48, both 0
→ 0 (heat still sets temperature 253.48), both heat 0 → 0, both weight 0 →
density 0 and temp 0. No curve zoom/pan or loop-mark drag handles; the key
list covers the selected parameter only; heat sets temperature independent of
fuel. Check: 123/123; see [docs/releases/web-0.40.0-web.1.md](releases/web-0.40.0-web.1.md).

## Browser curve editor (0.39.0-web.1)

The web build (core 0.39.0, tag `web-v0.39.0-web.1`, rebased onto upstream v0.39.0 `1b1b217`) reads and writes the same
timeline fields (`snap`, `snap_step`, `loop_in`, `loop_out`, key
`interpolation: "bezier"`, `handle_in`, `handle_out`) and evaluates them with
`oe_timeline_value` in the real Rust timeline. The **Curves** panel under the
browser timeline draws one row per animated channel of the selected group,
with draggable keys, draggable round handles on Bezier keys of the selected
parameter (plus Reset handles), double-click add key, a key list table for the
selected parameter's keys, Snap with a snap step, and Loop in / Loop out /
Clear loop with shading on the timeline and playback wrap. It has no key
copy/paste, right-click menu, curve zoom/pan or loop-mark drag handles; the
key list covers the selected parameter only; Particle Emitter and Burst keys
are not applied in the browser (all added in 0.40.0-web.1 below). Measured
browser numbers and the 106/106
check are in [docs/releases/web-0.39.0-web.1.md](releases/web-0.39.0-web.1.md);
the desktop curve editor above has the right-click menu, zoom/pan and
per-node key list.

## What is checked headless, and what still needs a display or hardware GPU

Checked headless on this host with Mesa lavapipe 25.2.8 software Vulkan: key
sampling, Bezier curve evaluation and handles, snapping and loop range, the
timeline/curve-editor/key-list unit tests, the light and dark curve editor UI
captures, the animation queue run (PNG sequence, MP4 when ffmpeg is present and
clean skip when `PATH` has no ffmpeg), the CLI/MCP commands and byte-identical
repeat frames. Measured curve evaluation cost, key list load and timeline scrub
frame time on `uw5bp8rgty` are in
[docs/releases/v0.38.0.md](releases/v0.38.0.md). The desktop window, mouse
dragging, right-click menus, real-time playback feel and hardware-GPU frame
rate are not checked on a physical display or hardware GPU here; they need a
real display and a hardware Vulkan adapter.
