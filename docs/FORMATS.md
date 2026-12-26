# File formats

## OpenVDB

`openember_io::write_vdb(path, grid, volume)` writes 32-bit float `density`
and `temperature` grids (plus a `velocity` vector grid when the volume has
nonzero velocity). `write_vdb_with_background(..., background)` sets a shared
scalar background value, and `write_vdb_with_options(..., compression)` and
`encode_vdb_with_options(...)` choose `VdbCompression::None`, `Zip` or `Blosc`.

### What is written

Two layouts are used:

- **Compact layout** for an uncompressed density/temperature volume up to
  128 cells an axis (unchanged from 0.26.0): file format version 224, library
  version tag 11.0, a fixed 36-byte UUID, file metadata count 0, grid count 2,
  no grid offsets. Grid type `Tree_float_5_4_3`, no compression (per-grid flag
  0 and node value byte 6), one 32^3 node at the origin, one 16^3 node, and
  one 8^3 leaf per leaf block with a value different from the background. Leaf
  values use VDB order `z + 8 * y + 64 * x`; every voxel in a written leaf is
  active. Grid metadata: `name`, `class = "fog volume"`,
  `file_compression = "none"`, `is_saved_as_half_float = false`,
  `file_bbox_min`, `file_bbox_max` (`vec3i`), `world_bbox_min`,
  `world_bbox_max` (`vec3s`). Transform is an `AffineMap` with diagonal scale
  equal to `grid.cell_size`.
- **OpenVDB-rs layout** for a velocity grid, Zip/Blosc compression, or any
  axis over 128 cells: version 224 with random-access grid offsets, density
  and temperature as `FloatGrid` and velocity as `Vec3SGrid` (`velocity`,
  class `unknown`, vector type `contravariant relative`). Full-grid
  `file_bbox_min`/`file_bbox_max` metadata is written so uniform grids keep
  their extent. Zip uses class `unknown` for density/temperature because
  OpenVDB disables Zip on fog-volume grids; Blosc and none keep class
  `fog volume`.

Limits: grids up to **512 cells on one axis and 512^3 cells in total** (writer and
reader). `VdbSlabWriter` is the chunked writer: `create`, one `write_slab` per z
(and `write_velocity_slab` when velocity is on), then `finish`; it keeps only
non-background voxels in the sparse tree, so the caller never builds a dense
volume. The `.ember` export block stores `vdb_compression` (`none`, `zip`,
`blosc`; default `none`) and `vdb_background` (default 0.0), and the VDB export
writes through `write_vdb_with_options` with them. Writing level-set grids is
not supported. Details and samples are in `docs/VDB.md`.

### Reading

`openember_io::read_vdb(path)` and `openember_io::decode_vdb(bytes)` decode
`density` (or a float level-set grid when no density grid exists),
`temperature`, a `Vec3S` `velocity` grid and a second level-set grid beside
density from a real OpenVDB file into a dense `Grid` and `Volume`. The reader
is built on the pure-Rust `OpenVDB-rs` library. It reads the files this crate
writes and other OpenVDB files in the formats that library handles (versions
220 to 225, 5-4-3 trees, none, zip, active-mask and Blosc compression, packed
half-float values, linear uniform scale transforms). Grids other than 32-bit
float density/temperature/level-set and vector velocity are listed but not
decoded, and grids over 256 cells on an axis or 256^3 cells in total are
refused because the reader materializes a dense array. Full coverage and
limits are in `docs/VDB.md`. The CLI and MCP command is `openember-cli vdb read
<file.vdb> [--out volume.json]` and `vdb write <volume.json> --out <file.vdb>
[--compression none|zip|blosc]`.

### Checks

- `crates/openember-io/tests/vdb.rs` reads the compact bytes with its own
  parser. It checks the magic, version, grid count, grid names, type, metadata,
  transform, node masks, compression bytes, active value count, min/max, one
  sampled voxel, and that the file ends exactly after the last grid.
- `crates/openember-io/tests/openvdb.rs` reads the file with `OpenVDB-rs`, an
  independent OpenVDB implementation. It reads both grids, names them and
  reports their active voxel counts.
- `crates/openember-io/tests/vdb_roundtrip.rs` writes a volume, reads it back
  with `read_vdb`, and checks every density, temperature and velocity cell and
  the grid metadata against the input. It also covers real Zip and Blosc
  compression flags and round-trip, a 160^3 write and read, level-set read
  (primary and beside density), the sample files and wrong-type grids.
- `crates/openember-cli/tests/vdb.rs` writes a volume JSON file to VDB, reads
  it back with `--out` and `--json`, writes the decoded JSON again and checks
  the cells and metadata match, including velocity and compression.
- `examples/plume.vdb` (593,167 bytes), `examples/velocity.vdb` (1,053,365
  bytes) and `examples/levelset.vdb` (112,555 bytes); see `examples/README.md`.

**Not verified: opening the file in Blender or Houdini.** No copy of either
program is on this machine. A person must open one exported file in each before
"opens in Blender" can be claimed. The structural and reader checks above are
the strongest proof this machine can give.

## PNG flipbook

`openember_io::density_front(grid, volume, width, height)` builds an
orthographic **front** view: x across, y up, maximum density through z. Smoke
is white; alpha comes from density (`alpha = density * 170`, clamped). Zero
density is fully transparent.

`write_density_png` writes one frame. `write_sheet_png` blends up to 16 tiles
into a 4x4 sheet on a dark background. `write_rgba_png` is the encoder used by
all three.

Example:

```
cargo run -p openember-io --example flipbook -- --range 0..11 --out out/flipbook
```

This runs a real 32^3 plume for 12 frames, writes `frame_0000.png` to
`frame_0011.png`, `sheet.png`, and one `plume.vdb`. Real output: frames about
1.4 KB each, sheet 16,507 bytes, VDB 571,397 bytes.

## Scene JSON

`openember_io::Scene` is version 1:

```json
{
  "version": 1,
  "preset": "plume",
  "sim": { "dt": 0.016666668, "substeps": 2, "...": "all 18 SimParams fields" },
  "render": {
    "exposure": 1.2,
    "smoke_sigma": 7.0,
    "emission": 0.0,
    "fire_threshold": 1.6,
    "zoom": 1.0
  }
}
```

The three burner fields (`burner_holes`, `burner_spacing`, `confinement`) have
serde defaults, so older version 1 scenes still load. `save_scene` always
writes version 1. `load_scene` gives `cannot read <path>`
for a missing file and `scene version N is not supported; this build reads
version 1` for a wrong version. Unknown fields are ignored by serde, including
nested unknown fields, and are therefore not saved back.

Four presets ship in `presets/`: `plume`, `explosion`, `candle`, `chimney`.
`load_preset(name)` reads `presets/<name>.json`; an unknown name gives a clear
error listing the four names.

## Node graph document (.oeg)

`openember-graph` saves the whole graph as one JSON file. The app reads this
format; the CLI and the MCP server still use scene JSON.

```json
{
  "version": 1,
  "name": "plume",
  "graph": {
    "nodes": [
      {
        "id": 1,
        "name": "Shape",
        "type": "shape",
        "kind": "torus",
        "size": [0.4, 0.4, 0.4],
        "radius": 0.1,
        "shell": 0.0,
        "height": 0.4,
        "capped": true,
        "major_radius": 0.5,
        "minor_radius": 0.14,
        "position": [0.0, -0.45, 0.0],
        "rotation": [0.0, 0.0, 0.0],
        "falloff": { "mode": "radial", "distance": 0.04 },
        "holes": []
      }
    ],
    "links": [
      {
        "from": { "node": 1, "pin": { "kind": "shape", "direction": "output" } },
        "to": { "node": 2, "pin": { "kind": "shape", "direction": "input" } }
      }
    ],
    "next_id": 6
  }
}
```

- `type` is the node kind: `simulation`, `emitter`, `shape`, `force` or
  `render`. The rest of the node object is that kind's parameter set.
- A pin carries a type (`shape`, `emitter`, `force`, `simulation`) and a
  direction. A link always goes from an output pin to an input pin of the same
  type.
- Rules: one Simulation node per document; an output pin feeds one input pin;
  an input pin takes many links; a cycle is refused.
- Every field has a default, so a file that misses a field still loads and that
  field takes its default. A document version above 1 is refused. Unknown
  fields are ignored, the same as scene JSON.
- `Document::compile()` gives `CompiledGraph`: the frozen `SimParams`, the
  emitter list, the Render node's look and the grid resolution. The step is
  `1 / frame_rate`.
- The plume preset is built in code by `presets::plume_document()`. A test
  compares all 18 `SimParams` fields with `ScenePreset::Plume.params()` and
  with `presets/plume.json`.

### Shapes

A Shape node has four kinds, and only the fields of its kind are read:

| kind | fields |
| --- | --- |
| `box` | `size` (x, y, z extents) |
| `sphere` | `radius`, `shell` (above zero makes a hollow ball) |
| `cylinder` | `radius`, `height`, `capped` (false is a tube wall `shell` thick) |
| `torus` | `major_radius`, `minor_radius` |

`position` is in metres from the centre of the simulation box. `rotation` is
Euler degrees about x, then y, then z. `holes` cuts box, sphere or cylinder
regions out of the shape; a hole position is in the shape's local space, so it
moves and turns with the shape. `falloff` is `none` or `radial`, and a radial
falloff drops to zero over `distance` metres measured from the surface inwards;
a distance of zero means no falloff.

### How an emitter reaches the solver

An emitter has three separate outputs. `sample::emitter_fields` samples every
active emitter into one box of cells and returns a density target from `fuel`,
a temperature target from `temperature`, and a velocity target from `velocity`
direction times `velocity_rate`, with a small deterministic jitter so a wide
emitter is not a uniform jet. `GpuSolver::inject_fields` then holds each cell at
those targets: density, temperature and velocity are each mixed towards the
source value by the per-cell weight. Each emitter carries a blend `weight`
from 0 to 1 (default 1.0 when absent); overlapping emitters mix in proportion
to their weights, so several sources feed one Simulation with a chosen mix.
Nothing is burned, so two emitters with
the same `fuel` and different `temperature` give the same density and different
heat.

The old presets keep the numbers they had: their `fuel` is the old fuel times
the old temperature, so the density is the load they used to burn, and their
`temperature` is the old heat. `ignition_temperature` no longer matters for a
graph preset.

`sample::emitter_field` still exists and still writes the fuel field, but the
app no longer uses it for graph presets.

Three shape presets ship as graph documents: `box_jet`, `hollow_torus` and
`two_emitters`, from `presets::graph_preset(name)` and listed in
`presets::GRAPH_PRESET_NAMES`.

### Forces

A Force node has a kind, a mode and a mask. `mode` is `volume`, `particles` or
`both` (the default, and what files without the field read as): `volume` runs
only in the solver, `particles` runs only on the particle flight, and `both`
runs in both. Only the fields of its kind are read:

| kind | fields |
| --- | --- |
| `noise` | `strength`, `scale` (metres), `speed`, `octaves` (1 to 4), `seed` |
| `wind` | `strength`, `direction` |
| `vortex` | `strength`, `axis`, `position`, `radius` |
| `point` | `strength`, `position`, `radius`, `attract` (true pulls in) |
| `directional` | `strength`, `axis` |

`position` is in metres from the centre of the box. `rotation` is Euler degrees
and turns `direction` and `axis`, the same way it turns a shape. An old file
with `frequency` still loads; `frequency` is the old name of `scale`.

`mask` says which channels the force may touch:

```json
"mask": { "density": false, "temperature": false, "velocity": [true, true, true] }
```

A force with every channel false does nothing. The velocity entries gate the
three acceleration components. The density and temperature entries let the
force carry that field along, using its own velocity, sampled from the field
copy of the last step. The three force presets tick velocity only, because a
force that also carries the smoke is hard to aim.

The mask chain: when a Force node is linked into another Force node, the
upstream mask limits the downstream one. The compiler ANDs every mask in the
chain, so a downstream force can only ever touch fewer channels than its
parent. A test uses two nested masks: velocity x only, then all, and the
second force compiles to velocity x only.

The solver applies the forces at every substep, before advection. A force list
off the end of the chain goes to `GpuSolver::step_with_forces`, which runs one
compute dispatch per force per substep. An empty force list gives the same
numbers as `GpuSolver::step_device`; a test checks that bit for bit.

### Colliders

A Collider node feeds the Simulation node's collider input. Its kind picks the
fields that are read:

| kind | fields |
| --- | --- |
| `box` | `size`, `position`, and `open` with `side` (0..5 = +x, -x, +y, -y, +z, -z) to leave one face out |
| `sphere` | `radius`, `position` |
| `plane` | `radius` (half thickness), `position`, `normal` |
| `mesh` | `mesh`, the path of an OBJ file, and `position` |

`one_way` with `normal` makes a collider block only the flow that moves along
the normal, and lets flow the other way pass.

The graph voxelises every collider onto the grid once, at load, into a mask of
0 and 1 per cell (`colliders::voxelise`). The app hands those masks to
`GpuSolver::apply_colliders` before each step. A solid cell loses its velocity,
density and temperature, so smoke stays out.

The OBJ loader reads vertices and faces only: no materials, no normals, no
texture coordinates. `v`, `f a b c`, `f a/b`, `f a//b` and `f a/b/c` are read,
and a polygon is fanned into triangles. A file over 256 KiB, over 20 000
triangles, or with no triangles is refused with a sentence that says which
limit it broke (`GraphError::Mesh`). A mesh cell is solid when the distance
from its centre to a triangle is below half a cell diagonal.

### Volume masks

A Volume Mask node takes a Shape input and a Mask input, and feeds the
Simulation node's mask input. It has one channel (`density`, `temperature` or
`force`), a `strength` multiplier, an `invert` switch and its own fallback
shape. Inside the shape the channel is multiplied by `strength`; with `invert`
it is multiplied outside the shape instead. A mask linked into another mask
multiplies both factors, so masks chain.

Masks act on the solver's own fields, per cell, every frame: `masks::mask_fields`
builds one factor field per mask chain over the whole grid, and the app hands
them to `GpuSolver::apply_masks`, which multiplies density, temperature or a
velocity component by the factor. A force mask has no per-cell path, so the app
scales the compiled force strength by `masks::force_scale`.

### Particle 0.29.0 fields

A Particle Emitter node saves `lit` and `shadows` on its rendering parameters,
and `pause_until_unfreeze`, `unfreeze_min_sim_force`,
`unfreeze_min_particles_force`, `unfreeze_on_collision` and
`unfreeze_on_mask` on its particle parameters. All default to false/zero, so
old `.ember` files load unchanged. Mesh collider triangles are rebuilt from the
collider's OBJ path and scale at compile time and are not stored in the file.

### Render look

The Render node carries the look, so it saves and loads with the document:

| field | meaning |
| --- | --- |
| `ramp` | `blackbody` (default), `fire`, `smoke` or `ember`; the temperature to colour table. Old files with `fire`, `smoke` or `ember` keep that artist ramp |
| `tonemap` | `aces` or `filmic` |
| `gamma` | display gamma, default 2.2 |
| `bloom_strength`, `bloom_threshold` | glow on the brightest parts |
| `dof_focus`, `dof_strength` | focus distance in metres and blur amount |
| `background` | `flat` or `gradient`, with `background_top` and `background_bottom` |
| `lights` | up to four `{ position, radius, color, strength }` point lights |
| `grade` | `look` draws the graded look, `legacy` draws the old viewport look |

The panel's Render group has two boxes beside the sliders: **Legacy look**
turns the new look off, and **Low quality** drops the raymarch to 96 primary
steps and 8 shadow steps.

The look maths lives in the new `openember-look` crate: `BlackbodyRamp` with
editable control points (`kelvin`, `color`, `brightness`) and the `blackbody`,
`fire`, `smoke` and `ember` presets (`blackbody` is the default), `Tonemap` with the two curves, `Bloom`, `Dof`,
`Light` with `glow`, `Background`, and `grade` / `grade_with_world`, which turn
a linear frame into a display frame. `openember-render` is frozen, so the live
viewport still uses its own fixed look; the stills in `assets/screenshots` come
from `crates/openember-look/examples/stills.rs`, which raymarches the solved
volume and grades it with the new path.

Three collider presets ship: `smoke_wall`, `smoke_block` and `floor_mask`,
from `presets::graph_preset(name)`.

## Keymap and preferences

### User settings file

The small user settings file is `~/.local/share/openember/settings.json` on
Linux (`$XDG_DATA_HOME/openember/settings.json` when `XDG_DATA_HOME` is set).
It holds favourites, use counts, recent files, panel splits, Scene-view
options, the sparse `keys` map and the complete `preferences` object:

```json
{
  "keys": {
    "play_pause": "Space",
    "move_tool": "Shift+8"
  },
  "preferences": {
    "timeline_unit": "frames",
    "frame_rate": 60,
    "autosave_interval": 5,
    "autosave_folder": "autosave",
    "default_project_folder": "projects",
    "undo_depth": 100,
    "ui_scale": 1.0
  }
}
```

- `keys` holds only commands rebound away from the EmberGen default. The key
text is `Ctrl+`, `Shift+`, `Alt+` modifiers plus a key name such as `Space`,
`Enter`, `1` or `A`, for example `Ctrl+Shift+Z`.
- `preferences.timeline_unit` is `frames` or `seconds`. `frame_rate` is the
timeline simulation rate in frames per second (default 60). `autosave_interval`
is minutes between recovery autosaves; 0 turns autosave off. `autosave_folder`
is the folder for recovery `.ember` files; an empty value uses the data-folder
`autosave` folder. `default_project_folder` is the folder the Open and Save
dialogs start in. `undo_depth` is the number of graph edits that can be undone
(1 to 500). `ui_scale` is 0.75 to 2.00 and scales text and icons.
- Every field has a default. A settings file written before 0.21.0 loads with
the defaults above and keeps its other fields.

### Project file fields

A 0.21.0 `ember-project` file adds two optional top-level fields:

```json
"keymap": {
  "play_pause": "Space",
  "move_tool": "Shift+8"
},
"preferences": {
  "timeline_unit": "frames",
  "frame_rate": 60,
  "autosave_interval": 5,
  "autosave_folder": "autosave",
  "default_project_folder": "projects",
  "undo_depth": 100,
  "ui_scale": 1.0
}
```

`keymap` in a project is the full map, all 65 command ids to key text. It is
not sparse: a project carries the whole map so two users can open the same file
on different machines and see the same keys. `preferences` is the same object
as in the user settings file. Missing fields take their defaults. An old
project with an empty `keymap` keeps the user's current map, and an old project
with no `preferences` restores the EmberGen defaults. Opening a project
applies its `keymap` and `preferences` and writes them to the user settings
file; saving a project writes the current map and rows.

### Undo history in the project file

A 0.24.0 `ember-project` file is format version **5**. Version 5 adds the
`history` object, which saves the graph undo and redo stacks so Ctrl+Z and
Ctrl+Y keep working after the project is saved, closed and opened again:

```json
"history": {
  "undo": [ { "nodes": [], "links": [] } ],
  "redo": []
}
```

- Each entry is one graph, the same shape as `document.graph`. Entries are
  oldest first: the last `undo` entry is the next undo step and the last `redo`
  entry is the next redo step.
- Both stacks are trimmed to `preferences.undo_depth` (1 to 500, default 100)
  when the file is written and when it is read. The newest steps stay, so a
  saved project never writes more history than that setting allows. A history
  longer than the limit in a hand-edited file loads with its newest steps.
- A version 4 file (and any older project) still loads with an empty history.
  A file from a newer build is refused with one line that names its version.
- Opening a project replaces the canvas history with the file's history;
  opening any other document clears it, so a new document starts with no undo
  steps. The undo depth is applied before the history is restored.

## Render farm files

### Sequencer JSON

`openember render` (or `openember-cli render`) loads an `.ember` project with
`Project::parse_json`, compiles its graph with `compile_with_root`, and
simulates from frame 0 with the Simulation node's `1 / frame_rate` step. Frame
`N` is the state after simulation steps `0..=N`; frames are inclusive, sorted
and de-duplicated. A sequence file is a JSON object:

```json
{
  "name": "farm",
  "frames": [0, 1, 2],
  "resolution": "160x90",
  "camera": [
    { "frame": 0, "yaw": 0.0, "pitch": 0.0, "zoom": 1.0 },
    { "frame": 2, "yaw": 0.2, "pitch": 0.1, "zoom": 1.1 }
  ],
  "output": { "name": "farm", "pattern": "farm_{frame:04}.{ext}" }
}
```

- `frames` is an array of frame numbers or a string range (`"0..120"`, comma
  lists allowed).
- `resolution` is `"WIDTHxHEIGHT"` or `[width, height]`; a missing value uses
  the project export size.
- `camera` is an optional list of keys, one per frame or sparse. `yaw` and
  `pitch` are radians and `zoom` is the camera distance multiplier; missing
  fields take the project camera (`render.yaw`, `render.pitch`, `render.zoom`).
  Between two keys values interpolate linearly; before the first and after the
  last key the nearest key holds. A `camera` list in a job overrides one in the
  sequence and the sequence overrides the project camera. The offscreen
  renderer applies yaw, pitch and zoom through the same orbit and zoom controls
  as the viewport.
- `output` is an object with `name` and `pattern`, or a string pattern. `name`
  and `pattern` can also appear at the top level.
- `output.pattern` supports `{name}`, `{ext}`, `{frame}` and `{frame:0N}`
  (zero-padded to N digits). Without `{ext}` the format extension is added.
  The default pattern is `{name}_{frame:04}.{ext}`. The default name is the job
  name, sequence name, project export name, document name, then `frame`.
- `bit_depth` (16 or 32 for EXR, default 32) and `samples` (default 8) may be
  set in the sequence.

### Job JSON

A job file is one JSON object:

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
  "camera": [ { "frame": 0, "yaw": 0.0, "pitch": 0.0, "zoom": 1.0 } ]
}
```

- `project` is required. `sequence` is optional.
- `frame` is a range string (`0..120`, comma lists allowed) or `frames` is an
  array of frame numbers. An explicit CLI `--frame` wins.
- `out` is the output folder, relative to the job file's folder when given in
  the job. `format` is `png` (default), `exr` or `vdb`.
- `resolution` is `WIDTHxHEIGHT` or `[width, height]`. `bit_depth`, `samples`,
  `name`, `pattern` and `camera` are optional.
- Relative paths in a job file (`project`, `sequence`, `out`) resolve against
  the folder that holds the job file. CLI flag paths resolve against the
  current directory. CLI flags override job fields.
- `--json` prints one result object on success; progress lines go to stderr
  in that mode and to stdout in text mode. Exit code is 0 on success and 1
  with one `error:` line on bad input. See [RENDER-FARM.md](RENDER-FARM.md).
