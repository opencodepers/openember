# OpenEmber guide

OpenEmber is a free, open-source tool for real-time smoke, fire and explosions
in a box, for artists and technical directors who want to change a knob and see
the fire move now.

![The OpenEmber window with the panel, preset list and live smoke](assets/screenshots/app_window.png)

![A smoke plume rising from a source on the ground](assets/screenshots/plume_smoke.png)

![A yellow-orange fire plume with a grey smoke cap](assets/screenshots/plume_fire.png)

![A 128-cubed smoke plume rendered at 1280 by 720](assets/screenshots/plume_128.png)

## Quick start

Install Rust 1.95 or newer from [rustup.rs](https://rustup.rs), then:

```sh
git clone https://github.com/opencodepers/openember
cd openember
cargo run --release -p openember-app
```

Or install the app binary:

```sh
cargo install --path crates/openember-app
openember
```

The app opens a window with a parameter panel and a 3D viewport. It needs a
display and a Vulkan, Metal or DirectX 12 adapter.

On a headless machine, use the CLI instead. It needs no window and no GPU:

```sh
cargo run --release -p openember-cli -- doctor --json
cargo run --release -p openember-cli -- new scene.json --json
cargo run --release -p openember-cli -- run scene.json --frames 120 --out frames --json
```

`run` writes `frames/frame_0001.png` to `frame_0120.png` and a 4x4 `sheet.png`.
The scene is at 32³ by default; pass `--res 64` or `--res 128` to raise it.

## Presets

- **Plume**: three small smoke holes in a ring, for a billowing smoke plume.
- **Explosion**: a strong eight-frame burst that shrinks and breaks into burning fragments.
- **Candle**: a cream wax body, a black wick and a small yellow flame with a smoke thread.
- **Chimney**: a dark stone block with a hole and a tall grey column leaving the wall.

### Install from a release

Prebuilt binaries for Linux x86-64, macOS arm64 and Windows x86-64 are on the
[releases page](https://github.com/opencodepers/openember/releases). The
archives hold `openember` (the app), `openember-cli` and `openember-mcp`.

Linux:

```sh
curl -LO https://github.com/opencodepers/openember/releases/latest/download/openember-linux-x86_64.tar.gz
tar -xzf openember-linux-x86_64.tar.gz
mkdir -p ~/.local/bin
install -m 755 openember openember-cli openember-mcp ~/.local/bin/
```

macOS on Apple silicon:

```sh
curl -LO https://github.com/opencodepers/openember/releases/latest/download/openember-macos-arm64.tar.gz
tar -xzf openember-macos-arm64.tar.gz
mkdir -p ~/.local/bin
install -m 755 openember openember-cli openember-mcp ~/.local/bin/
```

On Windows, download `openember-windows-x86_64.zip` and unpack it. The release
builds are made by the `Release` workflow on a `v*` tag.

## Mesh shapes

The Shape node can read a Wavefront OBJ file, so a source can take the form of
a model instead of a primitive. The reader is in `crates/openember-mesh` and is
written for this project; it reads `v` and `f` lines, fans a polygon into
triangles, and ignores normals, texture coordinates, materials and groups.

On the Shape node, set `mesh.path` to a file and choose a mode:

- `emit` — the emitter fires from points sampled on the mesh surface. The
  sampling is area weighted and seeded, so the same seed gives the same points.
- `collide` — the mesh is a solid. A closed mesh has a well-defined inside, so
  its inside cells are marked solid; the solver needs no new boundary rule.
  Particle puffs also collide against the collider mesh's actual OBJ triangles
  with the collider's Bounce, Friction and Kill rows.

All the fields are used: `mesh.path`, `mesh.samples` (surface points to take),
`mesh.offset` (metres), `mesh.scale` (uniform), `mesh.density` (0 to 1, the
fuel of every sample), `mesh.temperature`, `mesh.mode` and `mesh.seed`. The mesh
is centred on its own bounds before the offset and scale are applied.

Mesh paths are read relative to the working folder; `Document::compile()` uses
the working folder, and `Document::compile_with_root(root)` joins a document's
own folder. A missing or broken file does not fail the document: the shape falls
back to its primitive and the panel shows one line, `mesh not found: <path>`.

Two sample meshes ship in `assets/meshes` and two presets use them:

| mesh | triangles | preset |
|---|---|---|
| `assets/meshes/funnel.obj` | 144 | `funnel_flame`, a flame rising out of a funnel |
| `assets/meshes/chalice.obj` | 240 | `chalice_smoke`, smoke pouring over the chalice rim |

Both meshes are our own work: `# OpenEmber sample mesh, made by the OpenEmber
authors, CC0`.

## Moving shapes

A Shape can move, scale and change strength as the shot runs. Its placement,
scale, density, temperature and emit speed are keyed on the same timeline as
every other animated value, so they get diamonds, the `linear` / `smooth` / `step`
curve kinds and a place in the scene file.

- `shape.position.0/1/2` and `shape.rotation.0/1/2` move the source.
- `shape.scale` grows or shrinks it.
- `shape.density`, `shape.temperature` and `shape.velocity` set its gain.

The solver reads the shape at every substep moment of a frame
(`frame + k / substeps`), so a fast move smears along its path instead of
jumping from one cell to the next.

Two presets use this:

| preset | what moves | keys |
|---|---|---|
| `sweeping_flame` | x from −0.42 to +0.42, smooth | `shape.position.0` at frames 30 and 50 |
| `pulsing_jet` | density 0.35 to 1.70 and scale 0.55 to 1.55 | `shape.density`, `shape.scale` at 30, 45, 60, 75, 90 |

## Masks

The **Volume Mask** node cuts smoke with a shape. Pick `sphere` or `box`, then
set where it sits and how big it is. Link its output to the Simulation's Mask
input and it runs on every step.

| row | what it does |
|---|---|
| centre x, y, z | where the mask sits, in metres from the box centre |
| size | the radius of a sphere, or the half-size of a box |
| softness | the width of the blended edge; 0 is a hard cut |
| **Keep** | the part that survives inside the shape: 0 removes everything inside, 1 cuts nothing |
| Cuts | `density`, `heat`, `both` or `velocity` |
| inside / outside | cut inside the shape, or keep only the inside |

`Keep` is the factor that is left, not the amount removed. A mask with
`Keep 0` wipes its channel inside the shape; `Keep 1` changes nothing.

`Cuts` picks the channel. `density` thins the smoke, `heat` drains the
temperature so a fire can be hollow, `both` does the two, and `velocity` slows
the gas inside the shape. The default is `density`.

Every row is keyed on the same timeline as the Shape rows (`mask.centre.0/1/2`,
`mask.size`, `mask.softness`, `mask.strength`, `mask.cuts`), with the same
diamonds and the same `linear` / `smooth` / `step` curves. A keyed mask moves
the cut as the shot runs. The `Cuts` key holds a number: 0 density, 1 heat,
2 both, 3 velocity.

The selected mask draws as a green wire shape in the viewport: three rings for a
sphere, twelve edges for a box, dashed when the mask keeps the outside. The card
in the graph carries a `mask` chip in the same colour.

Two presets need a mask:

| preset | what it shows |
|---|---|
| `half_room` | a box mask wipes the right half of the room, so the plume is cut down one side and leans as it climbs |
| `ball_cut` | a sphere mask eats the middle of a short explosion, so the blast burns as a shell around a dark core |
| `hollow_fire` | a sphere mask on `heat` drains the core of a hot ball, so the middle is dark and the shell still glows |

## Export




Every export runs without a window. In the app, the **Export** button opens the
same settings as a dialog. A script has two ways in: flags, or environment
variables. Flags win when both are given, the variables fill in the rest, and
the defaults come last. Both end in the same exporter, so the files and the
manifest are identical. The `openember-cli export flipbook` command calls that
same exporter too.

### From the command line

```sh
# A 4x3 flipbook of frames 1 to 24 at 512x288, as one atlas and one sidecar.
./target/release/openember --export flipbook --out assets/exports/plume_flip.png \
  --columns 4 --rows 3 --start 1 --end 24 --size 512x288

# A PNG sequence with a chosen name pattern.
./target/release/openember --export sequence --out assets/exports/plume_seq \
  --start 1 --end 24 --size 512x288 --pattern "{name}_{frame:04}.png"

# One linear HDR EXR per frame, and one VDB per frame at a 64 grid. The EXR
# keeps the light: a flame leaves values near 40, not 1.0.
./target/release/openember --export exr --out assets/exports/plume_exr \
  --start 40 --end 40 --size 160x90
./target/release/openember --export exr --out assets/exports/exr_hdr \
  --preset jet_engine --start 45 --end 45 --size 320x180
# Read a written EXR back: max, mean, and how many samples are above 1.0.
cargo run --release -p openember-io --example exr_stats -- \
  assets/exports/exr_hdr/exr_hdr_0045.exr
./target/release/openember --export vdb --out assets/exports/plume_vdb \
  --start 40 --end 40 --resolution 64

# A looping animated GIF of a fire preset, 24 frames a second, framed on the
# subject so the flame fills the picture.
./target/release/openember --export gif --out assets/exports/gif_flame/flame.gif \
  --preset hot_flame_iso --pass isosurface --start 20 --end 31 \
  --frames-per-second 24 --size 480x270 --fit subject

# A smoke column, the same way.
./target/release/openember --export gif --out assets/exports/gif_plume/plume.gif \
  --preset chimney_smoke --start 56 --end 67 \
  --frames-per-second 24 --size 480x270 --fit subject

# An MP4 of the same range. This needs ffmpeg on the PATH.
./target/release/openember --export mp4 --out assets/exports/flame.mp4 \
  --preset hot_flame_iso --pass isosurface --start 1 --end 24 \
  --frames-per-second 24 --size 320x180 --fit subject

# Launch clip: 10 seconds at 1920x1080 and 60 frames a second (600 frames).
# This writes assets/exports/launch_clip/launch_clip.mp4 and its manifest.json.
./target/release/openember --export mp4 \
  --project assets/samples/campfire-night.ember \
  --out assets/exports/launch_clip.mp4 \
  --start 0 --end 599 --fps 60 --size 1920x1080
```

`--out` is the folder the files land in. For a flipbook it names the run, and
the atlas takes that name inside it: `--out flip.png` writes `flip/flip.png`,
`flip/flip.json` and `flip/manifest.json`. A GIF and an MP4 work the same way:
`--out flame.gif` writes `flame/flame.gif`, `flame/flame.json` and
`flame/manifest.json`.

Other flags: `--step`, `--fps` (also `--frames-per-second`), `--pass`,
`--quality`, `--project <file.ember>` (an OpenEmber project with its graph,
camera and timeline), `--preset <name>` (any library preset), `--resolution`
(solver grid for VDB), `--pattern`, and `--fit subject`. `--project` and
`--preset` both replace the starting document; the later flag wins when both
are given.

### Every pass in one file

`--export exr-layers` writes one EXR per frame with five layers, so a comp
program gets the picture and the data from one file:

```sh
./target/release/openember --export exr-layers --preset jet_engine \
  --out assets/exports/exr_layers --start 45 --end 45 --size 320x180
```

| Layer | What it holds |
| --- | --- |
| `beauty` | The graded picture in linear light, values above 1.0 kept. |
| `density` | How much smoke is in each pixel. |
| `temperature` | How hot the gas is, through the fire ramp. |
| `velocity` | Which way the gas moves: red is x, green is y, blue is z. |
| `pressure` | The pressure of the last projection solve, grey with a warm and cool tint. |

`--export exr` still writes the beauty pass alone, as before. The export panel
has the same choice, and the scene remembers it.

`--fit subject` moves and zooms the camera so the part of the volume that
carries smoke or heat fills about 70 % of the frame; the rest of the framing
is unchanged. `--fit none` is the default. The environment variable is
`OPENEMBER_EXPORT_FIT=subject`. The camera is refitted on every frame, so a
plume that grows stays in the picture.

### From environment variables

Set `OPENEMBER_EXPORT_RUN` to a format and pick the rest with variables:

```sh
# A PNG sequence: 6 frames at 320x180, named plume_0040.png to plume_0045.png.
OPENEMBER_EXPORT_RUN=png \
  OPENEMBER_EXPORT_NAME=sequence_320 \
  OPENEMBER_EXPORT_START=40 OPENEMBER_EXPORT_END=45 \
  OPENEMBER_EXPORT_WIDTH=320 OPENEMBER_EXPORT_HEIGHT=180 \
  OPENEMBER_EXPORT_QUALITY=low \
  OPENEMBER_EXPORT_PATTERN='plume_{frame:04}' \
  ./target/release/openember

# A 2x3 flipbook of the same 6 frames: one atlas and one sidecar.
OPENEMBER_EXPORT_RUN=flipbook \
  OPENEMBER_EXPORT_NAME=flipbook_2x3 \
  OPENEMBER_EXPORT_START=40 OPENEMBER_EXPORT_END=45 \
  OPENEMBER_EXPORT_COLUMNS=2 OPENEMBER_EXPORT_ROWS=3 \
  OPENEMBER_EXPORT_WIDTH=320 OPENEMBER_EXPORT_HEIGHT=180 \
  OPENEMBER_EXPORT_PATTERN='flipbook_{frame:04}' \
  ./target/release/openember

# One linear float EXR frame, and one small VDB frame.
OPENEMBER_EXPORT_RUN=exr OPENEMBER_EXPORT_NAME=plume_exr \
  OPENEMBER_EXPORT_START=40 OPENEMBER_EXPORT_END=40 \
  OPENEMBER_EXPORT_WIDTH=160 OPENEMBER_EXPORT_HEIGHT=90 \
  OPENEMBER_EXPORT_PATTERN='plume_{frame:04}' ./target/release/openember

OPENEMBER_EXPORT_RUN=vdb OPENEMBER_EXPORT_NAME=plume_vdb \
  OPENEMBER_EXPORT_START=40 OPENEMBER_EXPORT_END=40 \
  OPENEMBER_EXPORT_RESOLUTION=32 \
  OPENEMBER_EXPORT_PATTERN='plume_{frame:04}' ./target/release/openember
```

A run writes `OPENEMBER_EXPORT_FOLDER/<name>/` (`assets/exports` by default) and
ends with `manifest.json`. It steps the solver from frame 0, so a run that
starts at frame 150 simulates 150 frames first.

Other variables: `OPENEMBER_EXPORT_STEP`, `OPENEMBER_EXPORT_PASS`,
`OPENEMBER_EXPORT_PROJECT` (path to an `.ember` project),
`OPENEMBER_EXPORT_RESOLUTION` (grid size of the exported scene) and
`OPENEMBER_EXPORT_FOLDER`.

**Formats**

| `OPENEMBER_EXPORT_RUN` | Files | Notes |
| --- | --- | --- |
| `sequence` / `png` | one PNG per frame | 8-bit sRGB with alpha, tone-mapped |
| `exr` | one EXR per frame | 32-bit float, linear HDR: the radiance read from the render's half-float target, scaled by the exposure and with no tone curve, so values above 1.0 are kept |
| `vdb` | one VDB per frame | OpenVDB, `density` and `temperature` as 32-bit float grids, uncompressed at the scene resolution |
| `flipbook` | one PNG atlas + one JSON sidecar + manifest | cells `columns x rows`, frames left to right, top to bottom |
| `gif` | one looping GIF + one JSON sidecar + manifest | 256 colours, no dithering, loops forever |
| `mp4` | one H.264 file + manifest | written through `ffmpeg`; fails with a clear message when ffmpeg is missing |

**Names**: `{name}`, `{frame}`, `{frame:04}` (zero padded) and `{ext}`. A
pattern without a frame token writes the same file again for each frame. The
frame number is the scene frame, not the loop index.

**Manifest** (`manifest.json`): name, start, end, step, width, height, pass,
quality, fps, format, pattern, columns, rows, frames, file count, the cancel
flag, and one entry per file with its relative path, frame, byte size and an
FNV-1a 64 checksum as 16 hex characters. The manifest does not list itself.

**Flipbook sidecar**: `flake_0150.json` next to the atlas holds `frame_width`,
`frame_height`, `count`, `columns`, `rows`, `atlas`, `start`, `end`, `step` and
`pass`. Cells the frames do not fill stay transparent.

**GIF sidecar**: `<name>.json` next to the GIF holds `gif`, `frames`, `fps`,
`pass`, `start`, `end`, `width`, `height`, `loop_count` (0 means forever), a
`palette` description and a `checksums` list with one FNV-1a 64 per frame.
The palette is built with **median cut** from the frames of the shot itself:
the colour space is split along its widest channel at the median until there
are 256 boxes and each box becomes the average of its colours. There is no
dithering. A grey ramp fills the palette only when the shot has fewer than 256
colours, so a mostly grey scene keeps fine steps in its smoke. The encoder is the `gif` crate
(version 0.14, MIT/Apache-2.0, pure Rust).

**MP4 and ffmpeg**: `--export mp4` pipes raw RGBA frames to
`ffmpeg -f rawvideo -pix_fmt rgba -c:v libx264 -pix_fmt yuv420p`. The Export
panel checks `ffmpeg` when MP4 is selected, shows whether it was found, and
disables **Start** with the clear line `mp4 export needs ffmpeg; install it and
try again` when it is missing. The same check runs before the CLI renders a
frame. When `ffmpeg` is not on the `PATH` the run stops before any frame is
rendered and prints exactly:

```
openember: mp4 export needs ffmpeg; install it and try again
```

It never writes an empty file and never writes a fake container. The Export
panel shows a progress bar with the frame count, elapsed time and time left
for a PNG sequence and for every other format; **Cancel** stops after the
current frame.

**What each pass means**

| Pass | What it writes |
| --- | --- |
| Beauty | The graded look: tonemapped, display-referred. The window and the PNG show this. |
| Shaded | The graded look with a stronger light term, for shape over glow. |
| Density, Temperature | The solver fields as plain grey and through the fire ramp. |
| Velocity | The solver velocity: direction as RGB, brightness from the speed. Rising gas is green. |
| Pressure | The pressure field of the last projection solve: grey with a warm sign tint where the pressure is positive and a cool one where it is negative. It is not the divergence; a vortex shows a dipole. |
| Matte, Depth | Coverage on a transparent background, and the distance to the first smoke sample. |
| Isosurface | The smoke surface at a density threshold, shaded from the density gradient. |

An EXR of Beauty holds the linear radiance before the tone curve, so it is
what a compositor wants: `exr_hdr_0045.exr` of `jet_engine` reaches **43.36** at
its brightest texel, with a mean of **1.25** and 10,576 of 172,800 samples above
1.0. An EXR of a data pass holds that field unclamped, so a velocity EXR is in
metres per second.

Examples in this repo: `assets/exports/sequence_320/`,
`assets/exports/flipbook_2x3/`, `assets/exports/plume_exr/`,
`assets/exports/exr_hdr/exr_hdr_0045.exr` and `assets/exports/plume_vdb/`.

## Controls

| Input | Action |
| --- | --- |
| Space | Play or pause |
| Right arrow | Step one frame while paused |
| R | Reset the camera |
| Drag in the viewport | Orbit the camera |
| Mouse wheel in the viewport | Zoom |
| Left panel | Every simulation and render parameter; each group has Reset |
| File menu | Save scene, open scene, export VDB |
| Presets menu | Plume, Explosion, Candle, Chimney |

The app chooses the substep count each frame from the maximum speed (CFL). The
panel shows the count it used. Turn off **Adaptive (CFL)** to hold a fixed
count; **Substep ceiling** caps the automatic count at 1 to 8.

## AI

`openember-cli` is made for agents: every command prints one JSON object with
`--json`, exits 0 on success and 1 on failure, and never asks a question. The
command table, JSON contract and examples are in [docs/AI.md](docs/AI.md).

`openember-mcp` exposes the same commands as MCP tools over stdio, plus
resources and prompts. Install it on your PATH:

```sh
cargo install --path crates/openember-mcp
```

Claude Code:

```sh
claude mcp add openember -e OPENEMBER_CPU=1 -- openember-mcp
```

Generic MCP client config:

```json
{
  "mcpServers": {
    "openember": {
      "type": "stdio",
      "command": "openember-mcp",
      "args": [],
      "env": { "OPENEMBER_CPU": "1" }
    }
  }
}
```

Start the client in the folder where files may be written; that folder is the
server's security boundary. The server speaks MCP revision 2025-06-18. It makes
no network calls and collects no data. `OPENEMBER_CPU=1` is optional.

## File formats

- **OpenVDB**: `density` and `temperature` as 32-bit float grids, an optional
  32-bit `velocity` vector grid, Zip or Blosc compression on write, and
  level-set read. Grids up to 256 cells an axis and 256³ cells in total. See
  [docs/VDB.md](docs/VDB.md) and [docs/FORMATS.md](docs/FORMATS.md).
- **PNG sequence and flipbook**: the exporter writes one PNG per frame, or one
  atlas of the columns and rows you pick, plus a JSON sidecar and a manifest.
  See [Export](#export). The older CLI commands `run` and `export flipbook`
  still write a density sheet from an orthographic front view.
- **Scene JSON**: version 1, with all simulation fields, the render look and
  the preset name. Four presets ship: `plume`, `explosion`, `candle`,
  `chimney`.
- **Keymap and preferences**: the small user settings file holds the sparse
  `keys` map and the seven preference rows; each `.ember` project holds the
  full keymap and the same preference object. See
  [docs/FORMATS.md](FORMATS.md).
- **Render farm**: a sequencer JSON file names frames, resolution, camera keys
  and output names; a job JSON file names the project, frames, output and
  format. See [docs/FORMATS.md](FORMATS.md) and
  [docs/RENDER-FARM.md](RENDER-FARM.md).

## Resolution and quality

The Simulation node owns two numbers: the cells on the longest axis and the
substeps per step. The **Quality** row in the left panel sets both together,
and the grid buttons below it set the cells alone (32, 48, 64, 96, 128). A
change rebuilds the volume at the new size and reseeds the scene; both numbers
are saved in the scene JSON, and a scene file that predates them loads with the
old defaults.

| Level | Cells | Substeps | Step ms | Frame ms | Look vs Low |
| --- | --- | --- | --- | --- | --- |
| Low | 48 | 1 | 29.2 | 29.8 | — |
| Medium | 64 | 2 | 135.4 | 136.2 | 18.8 % of viewport pixels change |
| High | 96 | 2 | 384.9 | 385.7 | 20.9 % |
| Ultra | 128 | 4 | 1137.6 | 1138.1 | 22.1 % |

Measured on `chimney_smoke` at frame 80 on **lavapipe**, a software device, so
read them as relative costs, not hardware numbers. The plume stops gaining
visible detail at about **96³**: from High to Ultra another 22 % of the step
time buys a 1.2 point change in the picture.

The panel shows the measured timings under the grid buttons: the mean solver
step over the last 30 steps, the wall time of the last whole frame, and the
cells per second. `--ui-shot` prints the same line after writing the picture,
so a table can be collected from a script:

```sh
OPENEMBER_QUALITY=low OPENEMBER_PRESET=chimney_smoke ./target/release/openember \
  --ui-shot /tmp/shot.png --size 1600x1000 --view viewport --frame 80
# openember: low · 48³ · 1 substep · step 29.2 ms · frame 29.8 ms · 3.78 Mcell/s
```

`OPENEMBER_QUALITY=low|medium|high|ultra` sets the level at startup and wins
over the preset's own resolution. `OPENEMBER_PROJECT=path.ember` opens a
project before the shot, so any example can be captured through the app path.

## Keybindings and preferences

Open **Edit > Keybindings…** for the editable key map. Every action is in one
table, grouped by section. Type in the search box to find an action by name,
purpose or key. **Conflicts only** shows actions that share a key. A conflict
is drawn in red and the line above the table names both actions and the key,
for example `Conflict: Play / Pause and Move both use Space`. To rebind, click
the key button, press the new key, and press Escape to cancel. **Reset** puts
one action back on its EmberGen key; **Reset all to defaults** restores the
whole map.

The defaults follow the EmberGen documentation: Space play/pause, R reset, Z
step, Left/Right previous and next key, L loop, Shift+F frames/seconds, M
simulation, U unlit, B bounds, H shapes, Shift+B backplates, Shift+Q
manipulators, Ctrl+1/2/3 viewport quality, T focus active shape, numpad views
and orbit, Ctrl+F graph search, F frame the graph, Ctrl+G group, Delete/Backspace
delete, Ctrl+N new, Ctrl+O open, Ctrl+S save, Ctrl+Shift+S save as, Ctrl+E
export, Ctrl+Z undo, Ctrl+Y and Ctrl+Shift+Z redo, Ctrl+P parameter palette,
Ctrl+Shift+P recent projects and Ctrl+Q quit. Where the EmberGen docs give no
key, OpenEmber uses a clear key that does not collide: Home and End scrub to
the start and end, Shift+T frames all, G toggles the floor grid, W toggles the
wireframe mask, A cycles the AOV pass, Shift+A opens the add-node menu, ` opens
the curve editor. The numpad cannot be told from the number row here, so Move,
Rotate and Scale use Shift+8, Shift+9 and Shift+0, and pan uses Ctrl+Shift with
the numpad arrows.

Open **Edit > Preferences…** for the editor rows:

| row | default | what it does |
| --- | --- | --- |
| Timeline unit | Frames | the timeline clock shows frames or seconds |
| Timeline frame rate | 60 fps | the frame rate the timeline simulates at |
| Autosave interval | 5 minutes | minutes between recovery autosaves; 0 turns it off |
| Autosave folder | `autosave` | folder recovery `.ember` files are written into |
| Default project folder | `projects` | starting folder of the Open and Save project dialogs |
| Undo depth | 100 actions | graph edits that can be undone |
| UI scale | 1.00x | scale of all text and icons, 0.75x to 2.00x |

Every row saves at once to the small user settings file
(`~/.local/share/openember/settings.json` on Linux). **Reset to defaults**
restores the EmberGen values. The key map and the preferences also go into each
`.ember` project, so two users can keep different maps; opening a project
restores its map and rows and writes them to the user settings file. The file
layout is in [docs/FORMATS.md](docs/FORMATS.md).

## Performance

Times are milliseconds per full step on **lavapipe**, a software Vulkan device.
No hardware GPU was measured on this project. The 8 ms hardware frame gate is
therefore **open**; do not read these numbers as hardware results. Full table
and method: [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

| Resolution | 1 substep | 4 substeps | 8 substeps |
| --- | --- | --- | --- |
| GPU 128³ | 217.6 | 793.1 | 1583.4 |
| GPU 128³, 6 substeps | 868.8 | — | — |
| CPU 128³ | 248.3 | 900.5 | 1974.6 |
| GPU 64³ | 34.7 | 118.2 | 247.3 |
| CPU 64³ | 32.9 | 122.1 | 294.7 |
| GPU 256³, before 0.21.0 | 13180.6 | — | — |
| GPU 256³, after 0.21.0 | 11601.8 | — | — |

The 256³ rows are one full step at 8 pressure iterations on this build machine
with llvmpipe (LLVM 17.0.6), release build. They are step milliseconds, not a
60 fps claim. The 0.21.0 change skips a duplicate sanitize pass and keeps the
look hash and 32³ sums unchanged; full method is in
[docs/PERFORMANCE.md](PERFORMANCE.md).

Run it yourself:

```sh
cargo run --release -p openember-cli -- benchmark --matrix
OPENEMBER_CPU=1 cargo run --release -p openember-cli -- benchmark --matrix
```

With no adapter at all, the matrix uses the 32³ CPU fallback for every row.
With `OPENEMBER_CPU=1` it runs the CPU solver at all three sizes.

## Linked Shape particles, Force Mode and Preview channels (0.28.0)

A Particle Emitter wired to a Shape node now births its puffs on that shape:
any primitive (box, sphere, cylinder, cone, torus, plane, capsule) or resolved
mesh surface, placed by the shape's position, rotation and scale, on the
surface or in the volume per **Spawn on surface**. Without a linked Shape the
old Spawn shape row is used. The Shape tab shows the linked Shape's name and
hides the fallback rows.

Every Force node has a **Mode** row: **volume** (solver only), **particles**
(puffs only) or **volume and particles** (the default). Linked forces move
puffs with the solver's math and falloff curves for every kind, including
Line, Toroidal, Vector Field and Vorticles.

The **Preview** tab shows the export size card beside live **Density**,
**Temperature** and **Velocity** tiles, front max projections along z from the
solver volume, with a checkbox per channel and the measured maximum of each
channel. `--view preview` captures the same tab headlessly.

## Render farm and node examples

`openember render` (and `openember-cli render`) writes an `.ember` project to
PNG, EXR or VDB frames with no window. One frame range, a sequencer JSON file
or a job JSON file can name the frames, resolution, camera keys and output
names; the frame list, sequencer format and job format are in
[docs/FORMATS.md](FORMATS.md), and farm shards and determinism are in
[docs/RENDER-FARM.md](RENDER-FARM.md). Every one of the 45 node kinds has a
loadable example under `assets/examples/nodes/` with a row in
[docs/NODES.md](NODES.md).

## What it does not do yet

- No one has opened an exported VDB in Blender or Houdini. The format passes an
  independent reader, not those programs.
- No hardware GPU was measured. All GPU numbers come from software Vulkan.
- The MCP server is local stdio only: no HTTP transport, auth or multi-client
  support.
- No image import and no multiple lights. On the GPU path the render farm
  applies Scene-node look, camera FOV and placement, backplate, particle
  sprites and graph Volume Forces since 0.52.0. The CPU fallback draws a
  front projection with particle sprites and Volume Forces, is capped at 32³
  and does not apply Scene-node look or camera settings.
- An EXR holds one RGBA colour layer: no named AOVs, no deep samples, and no
  white point baked in (only the exposure).
- The VDB exporter writes one static grid set per file (density, temperature
  and optionally velocity, up to 256³) with no animation or VDB points; level
  sets are read but not written. MP4 export needs `ffmpeg` on the `PATH`.
- The macOS build is arm64 only. Windows and macOS binaries are built by CI but
  were not run on this machine.

## Documentation

- [docs/README.md](docs/README.md) is the index.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) has the crate map and data flow.
- [docs/PROGRESS.md](docs/PROGRESS.md) is the phase log with proofs and gaps.
- [CONTRIBUTING.md](CONTRIBUTING.md) gives the checks for a change.

## License

MIT. See [LICENSE](LICENSE). Copyright (c) 2026 The OpenEmber authors.
