# OpenVDB files

OpenEmber writes and reads real OpenVDB files. Four simulation fields are
carried: 32-bit float `density`, `temperature` and `fuel` fog-volume grids
(type `Tree_float_5_4_3`) and a 32-bit vector `velocity` grid (type
`Tree_vec3s_5_4_3`, OpenVDB's vector type). Reading also decodes level-set
grids (`class = level set`, a 32-bit float signed distance field). The CLI
and the MCP server share the command table for `export vdb`, `import vdb` and
`vdb`.

## Version 0.50.0: sequence import, field mapping, resampling and composition

### Sequence import

A **VDB Import** node reads a numbered sequence as one source. Turn on
**Sequence**, give a numbered file such as `fireball_0002.vdb` or a template
such as `fireball_{frame}.vdb`, and set **Start frame**, **End frame**, **Frame
padding** (default 4) and **Playback** (`loop`, `once` or `ping-pong`). Frame
numbers are absolute scene frames: frame 2 shows file 2, frame 3 shows file 3,
and outside the range the playback mode loops, holds or ping-pongs. The
timeline scrubs the sequence in the viewport and the solver reads the current
file as a **Density**, **Temperature** or **Fuel** source. A missing frame
stops the node with the frame number and path in its error line; a frame range
that ends before it starts is refused. `load_all` checks every file in the
range and records `frames_loaded`, the file grid list (`available_grids`), the
voxel size (`cell_size`) and the loaded frame (`loaded_frame`).

### Field mapping

`VdbFieldMap` has three entries, `density`, `temperature` and `fuel`. Each is
an imported grid name; an empty entry keeps the same-named grid. The node
panel lists the scalar grids found in the file (`density`, `temperature`,
`fuel`) and lets each field pick one. For example, mapping Fuel to
`temperature` makes the fuel field read the file's temperature grid. A mapping
to a grid the file lacks is refused with the scalar grid list in the message.

### Resampling onto the scene grid

The file is placed by its own voxel size in metres rather than stretched to
the box. A scene cell at position `p` maps to source index

`(p - offset) / (source_cell_size * scale) + (size - 1) / 2`

where `size` is the source grid size. **Nearest** rounds the source index;
**Trilinear** blends the eight neighbouring source cells. A point outside the
source extent, a value below `threshold` or an exact zero has no imported
value. The default is **Nearest**. The old proportional-to-box placement is
replaced by this physical mapping; `scale` and `offset` still move and resize
the volume in metres.

### Composition with the sim volume

After the scene is seeded, after every simulation step and on scene reset each
active import is composed into the live solver field for the current frame:

- **Union** (default): the simulation value stays where the import has no
  value, and the imported value replaces it where the import has a value.
- **Add**: the imported value adds to the live field.
- **Max**: the larger of the live and imported value is kept.

The composed field is uploaded to the solver at once, so the paused viewport
shows the same values the next step uses. Several active VDB Import nodes are
composed in graph order.

### CLI and MCP

`openember-cli import vdb <file>` accepts `--sequence`, `--frames
start..end|start-end|N`, `--remap nearest|trilinear|target=grid,...`,
`--composite union|add|max` and `--source density|temperature|fuel`; the MCP
`import vdb` tool has the same argument names. Without `--frames`, a numbered
file is scanned for its contiguous numbered neighbours. The JSON result adds
`scalar_grids`, `source_grid`, `field_map`, `resample`, `composite` and a
`sequence` object with `first_frame`, `last_frame`, `frames`,
`frame_padding`, `files` and `detail` (per-frame bytes, grids, source grid,
stats, minimum, maximum). Saved `.ember` files keep `field_map`, `resample`,
`composite`, `sequence`, `first_frame`, `last_frame`, `frame_padding` and
`playback`.

### Multi-frame proof: fireball frames 0..2

`assets/samples/fireball.ember` was simulated and exported at 32³ with all four
fields into `/tmp/v050-proof/appseq`:

```sh
openember --export vdb --project assets/samples/fireball.ember \
  --out /tmp/v050-proof/appseq/fireball --resolution 32 \
  --start 0 --end 2 --fields density,temperature,fuel,velocity
```

Three files were written: `fireball_0000.vdb` (1,377,281 bytes),
`fireball_0001.vdb` (1,377,281 bytes) and `fireball_0002.vdb` (1,481,777
bytes). Every frame was read by OpenVDB 14.0.0 Python (Python 3.11.16,
OpenVDB library 14.0.0, file format 225) and then imported by Blender 4.5.3
LTS (build 2025-09-09, hash `67807e1800cc`, bundled OpenVDB 12.0.0) using
`tools/vdb_roundtrip_check.py` with `--compare`:

```sh
for f in 0000 0001 0002; do
  /tmp/v049-tools/ovdb14/bin/python tools/vdb_roundtrip_check.py \
    /tmp/v050-proof/appseq/fireball_$f.vdb \
    --out /tmp/v050-proof/appseq/openvdb14_$f.json
  /tmp/v049-tools/blender-4.5.3-linux-x64/blender --background \
    --python tools/vdb_roundtrip_check.py -- \
    /tmp/v050-proof/appseq/fireball_$f.vdb \
    --compare /tmp/v050-proof/appseq/openvdb14_$f.json \
    --out /tmp/v050-proof/appseq/blender_$f.json
done
```

All three files are **32 × 32 × 32** with voxel size **0.0675 m**
(0.06750000268220901 m). Every frame holds `density`, `fuel` and `temperature`
as `FloatGrid` (`fog volume`) and `velocity` as `Vec3SGrid` (`unknown`). The
OpenVDB 14.0.0 read-back:

| Frame | Grid | Active voxels | Active bbox | Min | Max |
| --- | --- | --- | --- | --- | --- |
| 0 | density | 560 | (11,9,11)..(21,20,21) | 0.0 | 2.4030606746673584 |
| 0 | temperature | 560 | (11,9,11)..(21,20,21) | 0.0 | 3.5666255950927734 |
| 0 | fuel | 560 | (11,9,11)..(21,20,21) | 0.0 | 2.2302005290985107 |
| 0 | velocity | 32,761 | (0,0,0)..(31,31,31) | (-0.3299396336078644, -0.19952470064163208, -0.32383692264556885) | (0.29706019163131714, 2.3995702266693115, 0.2891203761100769) |
| 1 | density | 1,442 | (10,9,9)..(23,22,23) | 0.0 | 2.3886330127716064 |
| 1 | temperature | 1,442 | (10,9,9)..(23,22,23) | 0.0 | 3.5418097972869873 |
| 1 | fuel | 1,442 | (10,9,9)..(23,22,23) | 0.0 | 2.2188236713409424 |
| 1 | velocity | 32,760 | (0,0,0)..(31,31,31) | (-0.6119309067726135, -0.445481538772583, -0.5902650952339172) | (0.550397515296936, 2.347881317138672, 0.5675451755523682) |
| 2 | density | 3,118 | (8,9,7)..(25,24,25) | 0.0 | 2.4045827388763428 |
| 2 | temperature | 3,118 | (8,9,7)..(25,24,25) | 0.0 | 3.5894129276275635 |
| 2 | fuel | 3,118 | (8,9,7)..(25,24,25) | 0.0 | 2.2336649894714355 |
| 2 | velocity | 32,760 | (0,0,0)..(31,31,31) | (-0.7548089623451233, -0.6051192879676819, -0.7140663862228394) | (0.6725792288780212, 2.4836361408233643, 0.7215988039970398) |

Blender's `bpy.ops.object.volume_import` returned `FINISHED` for all three
frames and created `VOLUME` objects `fireball_0000`, `fireball_0001` and
`fireball_0002`, each with dimensions `[2.0924999713897705,
2.0924999713897705, 2.0924999713897705]` m. The script's comparison returned
`"matches": true` with no problems for all three frames: Blender and OpenVDB
14.0.0 saw the same grid names, types, classes, dimensions, voxel size, active
counts, active bounds, minimums and maximums. Blender 4.5.3 LTS bundles
OpenVDB 12.0.0 while the standalone read used OpenVDB 14.0.0; both agree.

### Houdini kit

Houdini is not installed on the build machine. The kit is in `docs/houdini/`:
`openember_vdb_roundtrip.py`, `README.md` with exact export/read/compare/
re-export/re-import steps and File Cache / Pyro wiring, and `HIP_NOTE.md`. The
script reads each numbered file through a File SOP in VDB mode, records grid
name, VDB class, value type, active resolution, voxel size, active-voxel
bounds and world bounds in `houdini_roundtrip.json`, exports the grids back
with a Geometry ROP as `roundtrip_0000.vdb`, ... and saves a `.hip`. The
Houdini box on the roadmap stays unticked and no Houdini claim is made until
Cudic runs the kit and records the numbers here.

## Version 0.49.0: volume export and import

### Export: one OpenVDB file per frame

`openember export vdb <scene>` (also `openember-cli export vdb <scene>`) runs
the scene and writes one OpenVDB file per selected frame into a destination
folder. Each file holds one grid per selected field, with the exact grid name
and type below, the scene voxel size in metres and the scene transform
recorded in every grid.

| Field | Grid name | Type | Class | Contents |
| --- | --- | --- | --- | --- |
| density | `density` | `Tree_float_5_4_3` | `fog volume` | smoke density |
| temperature | `temperature` | `Tree_float_5_4_3` | `fog volume` | temperature |
| fuel | `fuel` | `Tree_float_5_4_3` | `fog volume` | advected fuel |
| velocity | `velocity` | `Tree_vec3s_5_4_3` | `unknown` | velocity in metres per second (contravariant relative vector) |

Grid index `(x, y, z)` is x-major (`x + nx * (y + ny * z)`). The transform is a
uniform diagonal scale of `cell_size` metres; `(0,0,0)` is the centre of the
first cell. The file's `file_bbox_min` / `file_bbox_max` metadata is the full
grid extent. Compression `none` (default) keeps fog grids as `fog volume`;
`zip` switches scalar fog grids to class `unknown` (OpenVDB's own rule);
`blosc` keeps `fog volume`.

```sh
# frames 0..120 inclusive, grids density, temperature and fuel, into out/
openember export vdb scene.json --frames 0..120 --fields density,temperature,fuel --out out/

# all four grids, frames 0..1, folder mode, JSON result
openember-cli export vdb scene.json --frames 0..1 --fields density,temperature,fuel,velocity --out out/ --json
```

- **Arguments:** `<scene>` is a scene JSON file (`.json`).
- **Flags:** `--frames <range>` accepts `0..120`, `0-120` or one number `N`
  (meaning `0..N`; default `0..0`); `--fields <list>` is a comma-separated list
  of `density`, `temperature`, `fuel`, `velocity` or `all` (default all four);
  `--out <path>` is the destination folder such as `out/` (default `out`);
  `--compression none|zip|blosc` (default `none`); `--unit-scale <number>`
  sets metres per VDB unit (default `1.0`; use `0.01` for Unreal
  centimetres); `--up-axis y|z` sets the file up axis (default `y`); `--res <n>`
  and `--allow-large` choose the simulation grid; `--json` prints one JSON
  object.
- **Folder mode:** every file is written directly into the folder as
  `<scene_stem>_<frame:04>.vdb`, one file per frame. `files` lists those paths.
  The JSON result carries `scene`, `out`, `bytes`, `frame_range`, `frames`,
  `fields`, `grids`, `grid`, `compression`, `unit_scale`, `up_axis`, `files`
  and `elapsed_ms`.
- **Single-file form:** `--out name.vdb` (a path ending in `.vdb` that is not a
  folder) keeps the old single-file form and writes only the last frame of the
  range to that file.
- **Errors:** an empty or unknown field list, a bad frame range (`4..2`) or an
  unknown compression name is a `usage` error; a VDB larger than 512 cells on
  an axis or 512³ cells total is refused before simulation.
- **Export dialog:** Format **VDB sequence** shows **Fields** with checkboxes
  for Density, Temperature, Fuel and Velocity (all four ticked by default),
  frames start/end/step, **Destination folder** (files land directly in it),
  Compression and Background. Unticking every field shows a red error line and
  disables **Start**; an end frame before the start frame shows the same clear
  error. The chosen fields are saved in the `.ember` export block as
  `vdb_fields`; older projects without that row default to all four.
- **App `--export vdb`:** `--fields density,temperature,fuel` chooses the same
  grids; `--start`, `--end`, `--step` choose the range; `--compression`,
  `--vdb-background`, `--out` and `--resolution` work as before.
- **VDB Import transform:** the desktop VDB Import panel and `import vdb` take
  **Unit scale** (metres per VDB unit, default `1.0`) and **Up axis** (`y` or
  `z`, default `y`). Import multiplies the stored voxel size by `unit_scale` and a `z`
  file is turned into the Y-up scene at decode time. On the web, the VDB
  export row carries the same **Unit scale** and **Up axis** controls, and the
  sandbox export applies them through `oe_export_vdb_transform`.
- **PNG, EXR and particle exports are unchanged.**

The internal fuel field is now filled by the same source injection as density
(its target comes from the emitter fuel), advected with the velocity field and
kept on the live fuel texture, so `fuel` is a real advected grid and not a
zero-filled placeholder.

### Import: a .vdb as a source node

A **VDB Import** node reads a `.vdb` file, shows the volume in the viewport and
seeds the simulation from it. Its **Source** control chooses **Density** or
**Temperature**; older projects without `source` read Density. Source,
Scale, Threshold and Position offset are saved in `.ember` and also exist on
the generic **Import** node's volume section.

Accepted grids and what happens to the rest:

- `density` — required primary grid; a 32-bit float `fog volume` (`class =
fog volume`, `Tree_float_5_4_3`) in a 5-4-3 tree. A 32-bit float level-set grid
  (`class = level set`) is accepted as the primary scalar when the file has no
  `density` grid, and fills the same density source.
- `temperature` — optional 32-bit float `fog volume` grid named `temperature`.
  It is read when present and is required only when **Source** is Temperature;
  a density-only file with Source Temperature gives a clear error naming the
  file and the missing grid, and shows it in the node panel.
- `fuel` — optional 32-bit float `fog volume` grid named `fuel`; decoded and
  reported by `vdb read` / `import vdb`. At 0.49.0 it was not a source choice
  for the simulation; 0.50.0 adds **Fuel** as a source choice and as a field
  mapping target.
- `velocity` — optional `Tree_vec3s_5_4_3` vector grid named `velocity`;
  decoded for `vdb read` / `import vdb`, but it is not a source choice for the
  simulation.
- Everything else (other grid names, double/integer/bool/mask/point grids,
  extra grids with a decoded name, other vector types) is **not used**: it is
  listed by name under `other_grids` by `vdb read` and ignored by the import
  node. A grid named `density`, `temperature` or `velocity` with a type other
  than the one above is refused with a clear error rather than skipped.
- Only the first decoded grid of each name is used; all decoded grids must
  share the primary grid's extent and a uniform positive scale transform.
- The legacy `VDBLITE1` container still loads as a density-only source.

Placement uses Scale (default 1.0), Threshold (cells below it stay clear)
and Position offset (metres from the centre of the box). Density seeds the
solver's density field; Temperature seeds its temperature field, and both are
visible in the viewport after the grid is rebuilt. The file reader is the same
`openember_io::read_vdb` used by the CLI and MCP.

```sh
# inspect a file; prints grids, source stats and range
openember import vdb fireball_0002.vdb --source density --json

# add a VDB Import source node to a project (saved in place or --out)
openember import vdb fireball_0002.vdb --project scene.ember \
  --source temperature --scale 1.25 --threshold 0.001 --offset 0,0.25,0 --json
```

- **Arguments:** `<file>` is the `.vdb` file.
- **Flags:** `--project <in.ember>` adds a VDB Import node; `--out <out.ember>`
  saves there instead of in place; `--source density|temperature` (default
  `density`); `--scale` (default 1); `--threshold` (default 0);
  `--offset x,y,z` in metres (default `0,0,0`); `--json`. Without `--project`
  it inspects only and changes nothing.
- **Result:** `file`, `bytes`, `grid` (`size`, `cell_size`), `grids`,
  `source`, `stats`, `minimum`, `maximum`; with a project also `project`,
  `out`, `node_id`, `node` and `type`.

### MCP tools

The MCP server generates tools from the same command table, so **`export vdb`**
and **`import vdb`** sit beside the existing **`vdb`** tool with the same
argument names as the CLI: `scene`, `frames`, `fields`, `out`, `compression`,
`res`, `allow_large` for `export vdb`; `file`, `project`, `out`, `source`,
`scale`, `threshold`, `offset` for `import vdb`. `docs/MCP.md` lists both.

### Round-trip proof with real files (v0.49.0)

The proof file was exported from the built-in example scene
`assets/samples/fireball.ember` at 32³, frame 2, with all four fields:

```sh
openember --export vdb --project assets/samples/fireball.ember \
  --out /tmp/v049-proof/fireball --resolution 32 --start 2 --end 2 \
  --fields density,temperature,fuel,velocity
```

Result: `/tmp/v049-proof/fireball_0002.vdb`, **1,481,777 bytes**, frame **2**,
grid **32 × 32 × 32**, voxel size **0.0675 m** (0.06750000268220901 m),
uncompressed, OpenVDB file format 225. The check script is
`tools/vdb_roundtrip_check.py`. Run it with OpenVDB 14.0.0 Python, then inside
Blender 4.5.3 LTS with `--compare`:

```sh
/tmp/v049-tools/ovdb14/bin/python tools/vdb_roundtrip_check.py \
  /tmp/v049-proof/fireball_0002.vdb --out /tmp/v049-proof/openvdb14.json

/tmp/v049-tools/blender-4.5.3-linux-x64/blender --background \
  --python tools/vdb_roundtrip_check.py -- \
  /tmp/v049-proof/fireball_0002.vdb \
  --compare /tmp/v049-proof/openvdb14.json --out /tmp/v049-proof/blender.json
```

Runtimes: **OpenVDB 14.0.0 Python** (conda-forge `openvdb 14.0.0`, Python
3.11.16, `LIBRARY_VERSION (14, 0, 0)`, `FILE_FORMAT_VERSION 225`) and
**Blender 4.5.3 LTS** (build 2025-09-09, hash `67807e1800cc`; Blender's bundled
OpenVDB is 12.0.0, `FILE_FORMAT_VERSION 224`, and Blender's Python is 3.11.11).
Blender's `bpy.ops.object.volume_import` returned `FINISHED` and created a
`VOLUME` object named `fireball_0002` with dimensions
`[2.0925, 2.0925, 2.0925]` m. The script's `--compare` returned
`"matches": true` with no problems: both OpenVDB readers saw the same grid
names, types, classes, full dimensions, voxel size, active-voxel counts,
active bounding boxes and value ranges.

| Grid | Type | Class | Dimensions | Voxel size | Active voxels | Active index bbox | Min..max |
| --- | --- | --- | --- | ---: | ---: | --- | --- |
| `density` | `FloatGrid` | `fog volume` | 32 × 32 × 32 | 0.0675 m | 3,118 | (8,9,7)..(25,24,25) | 0.0..2.40458274 |
| `temperature` | `FloatGrid` | `fog volume` | 32 × 32 × 32 | 0.0675 m | 3,118 | (8,9,7)..(25,24,25) | 0.0..3.58941293 |
| `fuel` | `FloatGrid` | `fog volume` | 32 × 32 × 32 | 0.0675 m | 3,118 | (8,9,7)..(25,24,25) | 0.0..2.23366499 |
| `velocity` | `Vec3SGrid` | `unknown` | 32 × 32 × 32 | 0.0675 m | 32,760 | (0,0,0)..(31,31,31) | x -0.75480896..0.67257923, y -0.60511929..2.48363614, z -0.71406639..0.72159880 |

**Not verified in this VM: Houdini.** No portable Houdini is available here, so
the Houdini round trip is not run or claimed and the roadmap Houdini box stays
unticked. The OpenVDB 14.0.0 Python and Blender 4.5.3 LTS reads above are the
real-file round-trip proof.

## `vdb` read and write

## CLI and MCP

```sh
# Read a VDB file and print its grids and field statistics
openember-cli vdb read examples/plume.vdb --json

# Read it and save the decoded volume as JSON for editing or another tool
openember-cli vdb read examples/plume.vdb --out plume-volume.json --json

# Write a volume JSON file to a new VDB file, uncompressed by default
openember-cli vdb write plume-volume.json --out copy.vdb --json

# Write with Blosc compression (Zip is also accepted: --compression zip)
openember-cli vdb write plume-volume.json --out copy-blosc.vdb --compression blosc --json
```

- **Arguments:** `<action>` is `read` or `write`; `<path>` is the VDB file for
  `read` or the volume JSON file for `write`.
- **Flags:** `--out <path>` is the destination volume JSON for `read`
  (optional) and the destination VDB file for `write` (required); `--json`
  prints one JSON object; `--compression none|zip|blosc` chooses the write
  compression (default `none`).
- **`read` output:** `file`, `bytes`, `grid` (`size`, `cell_size`), `grids`
  (name, class, type, active voxels, background, bounding box), `density`,
  `temperature` (or `null`), `fuel` (or `null`), `velocity` (or `null`),
  `level_set` (or `null`) and `other_grids` (grid names in the file that were
  not decoded). Scalar
  statistics are `min`, `max`, `nonzero`, `cells`; velocity statistics are
  `min` and `max` per axis, `min_speed`, `max_speed`, `nonzero`, `cells`.
  With `--out` it also writes a volume JSON object, described below, where
  arrays are in x-major order: `x + nx * (y + ny * z)`.
- **`write` output:** `in`, `out`, `bytes`, `compression`, `grid`, `grids`,
  `density`, `temperature`, `fuel` and `velocity` (or `null`).
- **Volume JSON:** `{size, cell_size, density, temperature}`, with optional
  `fuel` (a scalar array), `velocity` (an array of `[x, y, z]` triples) and
  `level_set` (an array of signed distances). `read --out` adds `fuel` when
  the file has a fuel grid, adds `velocity` when the file has a velocity grid
  or nonzero velocity, and adds `level_set` when a level-set grid sits beside
  a density grid. `write` writes a velocity grid only when at least one
  velocity value is nonzero. Writing `level_set` is refused with a clear error;
  level-set files are read-only.
- **Error codes:** a missing or unreadable file is `io`; a malformed or
  unsupported VDB, grid or volume JSON is `vdb`; a bad action, compression
  name or missing `--out` is `usage`.
- The MCP server exposes the same command as the `vdb` tool because its tools
  come from `openember_core::COMMANDS`.

A density/temperature round trip is `vdb read in.vdb --out volume.json`
followed by `vdb write volume.json --out out.vdb`: both fields and their cells
come back exactly, and a nonzero velocity grid round-trips exactly too. The
tests do this in `crates/openember-cli/tests/vdb.rs` and at the library level
in `crates/openember-io/tests/vdb_roundtrip.rs`.

## What is covered

Writing (`crates/openember-io/src/vdb.rs`):

- `density`, `temperature` and `fuel` 32-bit float grids with grid class
  `fog volume` and type `Tree_float_5_4_3`, and a `velocity` vector grid named
  `velocity` with type `Tree_vec3s_5_4_3`, class `unknown` and vector type
  `contravariant relative`, written when any velocity component is nonzero.
  `write_vdb_with_fields` writes exactly the selected fields (0.49.0); the
  compact one-node writer still handles uncompressed density+temperature at
  128³ or less, and any selection with `fuel`, `velocity` or compression uses
  the OpenVDB-rs writer.
- **Uncompressed grids up to 128^3** use the compact one-node writer: file
  version 224 (library tag 11.0), no compression, one 32^3 root child at the
  origin and one 16^3 node with one 8^3 leaf per leaf block that has a value
  other than the background. Its bytes are unchanged from 0.26.0.
- **Every other write** goes through the OpenVDB-rs writer: any axis over 128
  cells (up to **512 cells on one axis and 512^3 cells in total**), a velocity
  grid, or Zip/Blosc compression. The saved `file_bbox_min`/`file_bbox_max`
  metadata is the full grid extent, so a uniform grid still reads back at its
  full size.
- **Chunked writer for big simulations (0.30.0):** `VdbSlabWriter` takes one
  z-slab at a time (`write_slab(z, density, temperature)` and, when velocity is
  on, `write_velocity_slab(z, velocity)`). The caller never builds a dense
  volume: only voxels that differ from the background go into the sparse
  OpenVDB tree, so memory follows the active voxels plus one slab. The
  documented limit is **512 cells on one axis and 512^3 cells (134,217,728) in
  total**; slabs must arrive in order from 0 and `finish()` refuses a missing
  slab. The reader materializes up to the same 512^3 limit. The OpenVDB-rs
  library builds the archive bytes in memory at `finish()`; the sparse tree
  keeps that well below a dense copy for a plume-like volume.
- **Export VDB settings (0.30.0):** the Export panel, `export vdb` /
  `--export vdb` (`--compression none|zip|blosc`, `--vdb-background <value>`)
  and the `.ember` export block (`vdb_compression`, `vdb_background`, serde
  defaults `"none"` and `0.0`) write through `write_vdb_with_options`.
- **Compression:** `--compression none` (default), `zip` (zlib on node value
  buffers) or `blosc` (byte shuffle plus LZ4). Files are written with
  OpenVDB's own rule: Zip is never applied to fog-volume grids, so when `zip`
  is requested the density and temperature grids use class `unknown` and the
  file really carries Zip data; with `none` or `blosc` they keep class
  `fog volume`. The tests check the compression flags with the independent
  OpenVDB-rs reader.
- A zero or chosen scalar background value, and a zero vector background for
  velocity. A scalar field equal to its background everywhere writes no
  active leaves.
- **Unit scale and up axis:** `write_vdb_with_fields_transform` and
  `write_vdb_with_options_transform` take `VdbTransform { unit_scale, up_axis }`.
  The stored voxel size is `cell_size / unit_scale`; Z-up swaps Y and Z in the
  file grid size, index order and velocity. The default transform keeps the
  compact bytes unchanged.
- Cell size is a uniform diagonal affine scale; grid index (0,0,0) is the cell
  centre.

Reading (`crates/openember-io/src/vdb_read.rs`) is built on the pure-Rust
`OpenVDB-rs` library, so real files from other tools are read as well as the
files OpenEmber writes:

- OpenVDB file versions 220 to 225, 5-4-3 trees, and the grids OpenVDB-rs
  reads: uncompressed, zip, active-mask and Blosc compressed data, plus
  16-bit packed half-float storage of float grids.
- A 32-bit float grid named `density` is the primary field. A 32-bit float
  grid named `temperature` is decoded when present; when absent the
  temperature field is zero and the JSON shows `temperature: null`. A 32-bit
  float `fog volume` grid named `fuel` is decoded into `Volume.fuel` when
  present and shown as `fuel` in the JSON (`fuel: null` when absent).
- A `Tree_vec3s_5_4_3` vector grid named `velocity` is decoded into
  `Volume.velocity`; when absent velocity is zero and the JSON shows
  `velocity: null`. A grid named `velocity` with another type is refused with
  a clear error.
- **Level-set grids:** a 32-bit float grid with grid class `level set` is
  decoded as a signed distance field. When the file has no `density` grid, the
  level-set grid is the primary scalar and its values fill `Volume.density`
  (the metadata still reports class `level set` and its own grid name). When
  a file has both `density` and a level-set grid, the level-set grid is decoded
  separately into `VdbVolume.level_set` (`info` plus dense `values`) and the
  CLI shows its statistics under `level_set`. A level-set grid with another
  type is not decoded and stays in `other_grids`.
- Bounds come from the saved `file_bbox_min`/`file_bbox_max` metadata when it
  is present, otherwise from the active-voxel bounding box. Values are placed
  at their grid coordinates and everything else is the background value.
- All decoded grids must share the primary grid's extent; the transform must
  be a uniform positive scale and becomes `cell_size`. `read_vdb_with_transform`
  multiplies that voxel size by `unit_scale` and swaps Y and Z back for a Z-up
  file, so a write at `0.01` with `z` and a read with the same settings returns
  the original grid, cell size, values and velocity.
- The dense result is limited to 512 cells along one axis and 512^3 cells in
  total. Non-finite values are refused.
- Symlinks, network paths and delayed loading are not used; the file is read
  in full.

The app's VDB Import node uses the same reader. Its **Source** control chooses
the density field (default) or the temperature field; the chosen field is
placed in the box with Scale, Threshold and Position offset. A file with no
temperature grid gives a clear error when Source is Temperature. It still
accepts the old `VDBLITE1` container as a density-only source.

## Units and axes

- **Unit scale: `--unit-scale` (default `1.0`).** The value is metres per VDB
  unit. A world cell of `cell_size` metres is stored with voxel size
  `cell_size / unit_scale`. With the default `1.0` the transform is a uniform
  scale of `cell_size` metres, so the 2.16 m simulation box at 128³ has
  0.016875 m cells. With `0.01` the same cell is stored as `1.6875` VDB units,
  which a program that reads VDB units as centimetres sees as 1.6875 cm.
- **Up axis: `--up-axis y|z` (default `y`).** `y` keeps the grid index
  `(x, y, z)` with +Y up and no rotation. `z` swaps Y and Z: the file grid has
  size `(nx, nz, ny)`, world cell `(x, y, z)` is stored at `(x, z, y)` and a
  velocity `(vx, vy, vz)` is stored as `(vx, vz, vy)`.
- **Reading back.** `vdb read` and `import vdb` take the same `--unit-scale`
  and `--up-axis` values. Reading multiplies the stored voxel size by
  `unit_scale` and swaps Y and Z back for Z-up, so a write at `0.01` with `z`
  followed by a read with `0.01` and `z` returns the original grid shape, cell
  size, values and velocity.
- Grid index (0,0,0) is the centre of the first cell and is at the world
  origin. The box therefore starts half a cell before the origin, at
  -0.5 × `cell_size` on each axis, and is not centred on it.

```sh
# Export for Unreal Engine: centimetre units, Z up, all four grids
openember export vdb scene.json --out out/ --unit-scale 0.01 --up-axis z

# The same transform on a standalone write, then read back unchanged
openember-cli vdb write volume.json --out out.vdb --unit-scale 0.01 --up-axis z
openember-cli vdb read out.vdb --out back.json --unit-scale 0.01 --up-axis z
```

The desktop Export panel has **Unit scale** and **Up axis** rows in the VDB
section with the same defaults. Both are saved in `.ember` as `vdb_unit_scale`
and `vdb_up_axis`; older projects without those rows default to `1.0` and `y`.
The MCP `export vdb` and `vdb` tools expose `unit-scale` and `up-axis`
arguments.

The Unreal Engine recipe from
([issue 4](https://github.com/opencodepers/openember/issues/4)) is now built
in: `--unit-scale 0.01 --up-axis z`. Unreal Engine 5.9 read a 91-frame 128³
sequence from v0.26.0 through its Sparse Volume Texture importer and drew it as
a Heterogeneous Volume; without the old manual ×100 scale and −90° roll the
volume appeared 2.16 cm wide and Y-up. Unreal was not available in this VM, so
the export settings are tested by the round-trip test, not by a new Unreal
render.

## What is not covered

- **Writing** level-set grids, staggered MAC grids, points, masks, double or
  integer value types, vector-only grids without scalar density/temperature,
  rotated/sheared/non-uniform transforms, or grids larger than 512 cells on an
  axis or 512^3 cells in total. Uncompressed output over 128 cells an axis, or
  any output with velocity or compression, uses the OpenVDB-rs layout (version
  224, random-access grid offsets) instead of the compact one-node layout.
  Zip on `fog volume` grids is not written as fog volume: it uses class
  `unknown` because OpenVDB disables Zip on fog volumes.
- **Reading** decodes only 32-bit float `density`, `temperature`, `fuel` and
  level-set grids and 32-bit `Tree_vec3s_5_4_3` velocity grids. Other names,
  double, integer, bool, mask, other vector types and point grids are listed
  under `other_grids` and not decoded. A grid named `density`, `temperature`,
  `fuel` or `velocity` with another type is refused with a clear error. Only the first
  grid of each name and one extra level-set grid are used; a second grid of a
  decoded name joins `other_grids`. Level-set-to-mesh conversion, narrow-band
  classification and gradient tools are not part of this reader.
- **Transforms:** uniform positive scale only. Rotated, sheared,
  non-uniform or nonlinear/frustum transforms are refused.
- **Size:** grids larger than 512 cells on an axis or 512^3 cells in total
  are refused because the reader materializes a dense array. The dense writer
  and the chunked writer share this limit.
- **Memory:** the dense writer and the reader materialize dense arrays, so a
  512^3 dense write needs several GB (three float fields plus the OpenVDB
  tree). The chunked `VdbSlabWriter` avoids the dense input and keeps only
  active voxels in the tree; OpenVDB-rs still holds the encoded archive in
  memory at `finish()`.

## Samples and checks

- `samples/vdb/candle_32.vdb`, `plume_48.vdb` and `vortex_32.vdb` (0.32.0):
  three small scenes with a README line each in `samples/vdb/README.md`,
  generated by `cargo test -p openember-io --test v032_vdb_samples write_samples
  -- --ignored` and checked by `the_sample_pack_has_three_small_scenes`.
- `examples/plume.vdb` (593,167 bytes): 32^3 density and temperature grid,
  uncompressed compact writer.
- `examples/velocity.vdb` (1,053,365 bytes): 24^3 density, temperature and
  velocity vector grid (Tree_vec3s_5_4_3) with a swirling plume.
- `examples/levelset.vdb` (112,555 bytes): 32^3 float level-set sphere signed
  distance field (`class = level set`, name `levelset`, Blosc compressed).
- Notes on all three are in `examples/README.md`. Regenerate the two new
  samples with `cargo test -p openember-io --test vdb_roundtrip write_examples
  -- --ignored`.
- `crates/openember-io/tests/vdb_roundtrip.rs` covers density/temperature
  round-trip, an 8×12×6 grid written at `unit_scale = 0.01` with Z-up and read
  back unchanged (shape, cell size, density, temperature, fuel and velocity),
  the independent OpenVDB-rs writer, velocity round-trip, real Zip
  and Blosc compression flags and round-trip, a 160^3 write and read, a
  chunked 300^3 write and read past the old 256 limit, chunked slab-order and
  velocity errors, level-set read (primary and beside density), the samples and
  the 512 refusal.
- `crates/openember-cli/tests/vdb.rs` covers the CLI JSON and text output,
  `--unit-scale` and `--up-axis z` write/read round-trip and usage errors,
  velocity + compression round-trip, level-set sample read and error codes.
- `crates/openember-io/tests/vdb.rs` parses the compact uncompressed bytes
  with its own parser; `vdb_bytes.rs` checks the 32^3 compact bytes match the
  stored fixture.

## Read-back in independent software (0.32.0)

Verified on cloud VM `uw5bp8rgty` (4 vCPU, 15 GiB RAM, no hardware GPU, Ubuntu
24.04) with portable tools unpacked under `/tmp` (no system packages
installed):

- **Blender 4.5.3 LTS**, build date 2025-09-09, from
  `blender-4.5.3-linux-x64.tar.xz`. Its bundled Python 3.11.11 `openvdb`
  module read every grid, and `bpy.ops.object.volume_import` loaded each file
  as a `VOLUME` object.
- **OpenVDB 14.0.0 Python** (PyPI package `openvdb` 14.0.0 in a portable
  Python 3.11.16 environment), file format version 225.
- **OpenEmber's own reader** (`vdb read` / `openember-io`).

The script walked every active voxel of every velocity grid through the
OpenVDB accessor and checked `isValueOn`, so a broken or missing leaf chunk
would show as a different count, bounding box or range. Blender and OpenVDB
14.0.0 returned identical numbers; OpenEmber's reader returned the same
active-voxel counts and value ranges (its saved grid bounding box is the full
grid extent, while Blender reports the active index bounding box). Blender's
`evalMinMax()` on vector grids reported component values that did not match
the per-voxel accessor values, so the velocity ranges below come from the
dense active-voxel walk in both OpenVDB readers.

| File | Grid | Active voxels | Active index bbox | Min..max |
| --- | --- | ---: | --- | --- |
| `samples/vdb/candle_32.vdb` | density | 10,240 | (8,0,8)..(31,31,31) | 0.0..0.84673643 |
| 32³, cell 0.02, 405,945 bytes | temperature | 11,264 | (0,0,8)..(31,31,31) | 0.0..4.15165234 |
| `samples/vdb/plume_48.vdb` | density | 11,004 | (5,1,10)..(33,47,38) | 9.4764e-6..0.98410511 |
| 48³, cell 0.025, 1,329,667 bytes | temperature | 11,004 | (5,1,10)..(33,47,38) | 1.2266e-5..1.58726692 |
| | velocity | 10,915 | (5,0,10)..(33,47,38) | x -0.53889853..0.43859014, y 0.36..1.26, z -0.43419269..0.59037864 |
| `samples/vdb/vortex_32.vdb` | density | 2,752 | (4,12,4)..(27,19,27) | 0.00101933..0.92157328 |
| 32³, cell 0.03, 1,021,484 bytes | temperature | 2,752 | (4,12,4)..(27,19,27) | 0.00246438..2.45335650 |
| | velocity | 2,688 | (4,12,4)..(27,19,27) | x ±0.89915055, y 0.00284475..0.24251929, z ±0.89915055 |
| `/tmp/v032-vdb-proof/large_300_velocity.vdb` | density | 135,632 | (84,84,0)..(216,217,299) | 1.11249995..5.23999977 |
| 300³, cell 0.01, 10,500,579 bytes | temperature | 135,632 | (84,84,0)..(216,217,299) | 1.70000005..5.98999977 |
| | velocity | 135,632 | (84,84,0)..(216,217,299) | x -0.26153338..0.262, y -0.26167372..0.26160926, z 0.5..0.799 |
| `examples/velocity.vdb` | density | 4,728 | (4,0,4)..(20,23,20) | 4.9671e-9..2.0 |
| 24³, cell 0.09, 1,053,365 bytes | temperature | 4,728 | (4,0,4)..(20,23,20) | 1.2418e-8..5.0 |
| | velocity | 4,728 | (4,0,4)..(20,23,20) | x ±0.33333334, y 4.9671e-9..2.0, z ±0.33333331 |

The 300³ proof has 844 leaf nodes and 12 non-leaf nodes spread across the
whole z range and past the old 256 limit. Its saved file bounding box is the
full grid `(0,0,0)..(299,299,299)`; Blender imported it as a `VOLUME` object
with dimensions `[1.43, 1.43, 3.03]`. The other Blender `VOLUME` object
dimensions were `[0.62, 0.62, 0.46]` (candle), `[0.975, 1.175, 0.775]`
(plume), `[0.93, 0.45, 0.93]` (vortex) and `[2.07, 2.07, 2.07]` (examples
velocity). Generate the proof file with
`cargo test -p openember-io --test v032_vdb_samples write_proof_300 -- --ignored`.
`Houdini` was not tested; no portable copy was installed.

**Not verified: Houdini.** No portable Houdini is available, so "opens in
Houdini" is not claimed. The writer's bytes and the reader's output are
checked with the crate's own parser, the independent OpenVDB-rs reader and
writer, and now Blender 4.5.3 LTS OpenVDB and OpenVDB 14.0.0 Python. The
binary layout the compact writer produces is described in `docs/FORMATS.md`.
