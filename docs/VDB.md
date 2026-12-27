# OpenVDB files

OpenEmber writes and reads real OpenVDB files. Three field types are carried:
32-bit float `density` and `temperature` fog-volume grids and a 32-bit vector
`velocity` grid (type `Tree_vec3s_5_4_3`, OpenVDB's vector type). Reading also
decodes level-set grids (`class = level set`, a 32-bit float signed distance
field). The CLI and the MCP server share one command, `vdb`, for both
directions; `export vdb` still simulates a scene and writes a VDB file as well.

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
  `temperature` (or `null`), `velocity` (or `null`), `level_set` (or `null`)
  and `other_grids` (grid names in the file that were not decoded). Scalar
  statistics are `min`, `max`, `nonzero`, `cells`; velocity statistics are
  `min` and `max` per axis, `min_speed`, `max_speed`, `nonzero`, `cells`.
  With `--out` it also writes a volume JSON object, described below, where
  arrays are in x-major order: `x + nx * (y + ny * z)`.
- **`write` output:** `in`, `out`, `bytes`, `compression`, `grid`, `grids`,
  `density`, `temperature` and `velocity` (or `null`).
- **Volume JSON:** `{size, cell_size, density, temperature}`, with optional
  `velocity` (an array of `[x, y, z]` triples) and `level_set` (an array of
  signed distances). `read --out` adds `velocity` when the file has a velocity
  grid or nonzero velocity, and adds `level_set` when a level-set grid sits
  beside a density grid. `write` writes a velocity grid only when at least one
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

- `density` and `temperature` 32-bit float grids with grid class `fog volume`
  and type `Tree_float_5_4_3`, and a `velocity` vector grid named `velocity`
  with type `Tree_vec3s_5_4_3`, class `unknown` and vector type
  `contravariant relative`, written when any velocity component is nonzero.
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
  temperature field is zero and the JSON shows `temperature: null`.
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
  be a uniform positive scale and becomes `cell_size`.
- The dense result is limited to 512 cells along one axis and 512^3 cells in
  total. Non-finite values are refused.
- Symlinks, network paths and delayed loading are not used; the file is read
  in full.

The app's VDB Import node uses the same reader and places the density field in
the box. It still accepts the old `VDBLITE1` container for older projects.

## Units and axes

- **Unit: metres.** The transform is a uniform scale of `cell_size` metres. The
  simulation box is 2.16 m wide, so a 128³ grid has 0.016875 m cells.
- **Up axis: +Y**. The file stores grid index `(x, y, z)` with no
  rotation.
- Grid index (0,0,0) is the centre of the first cell and is at the world
  origin. The box therefore starts half a cell before the origin, at
  -0.5 × `cell_size` on each axis, and is not centred on it.

A program with another unit or up axis needs a transform on import:

| Program | Unit, up axis | Scale | Rotation |
| --- | --- | --- | --- |
| Unreal Engine | cm, Z | ×100 | roll −90° about X |

The Unreal row is a user report, not a check on this project's machines:
Unreal Engine 5.9 read a 91-frame 128³ sequence from v0.26.0 through its Sparse
Volume Texture importer and drew it as a Heterogeneous Volume
([issue 4](https://github.com/opencodepers/openember/issues/4)). Without the
scale the volume is 2.16 cm wide.

## What is not covered

- **Writing** level-set grids, staggered MAC grids, points, masks, double or
  integer value types, vector-only grids without scalar density/temperature,
  rotated/sheared/non-uniform transforms, or grids larger than 512 cells on an
  axis or 512^3 cells in total. Uncompressed output over 128 cells an axis, or
  any output with velocity or compression, uses the OpenVDB-rs layout (version
  224, random-access grid offsets) instead of the compact one-node layout.
  Zip on `fog volume` grids is not written as fog volume: it uses class
  `unknown` because OpenVDB disables Zip on fog volumes.
- **Reading** decodes only 32-bit float `density`, `temperature` and level-set
  grids and 32-bit `Tree_vec3s_5_4_3` velocity grids. Other names, double,
  integer, bool, mask, other vector types and point grids are listed under
  `other_grids` and not decoded. A grid named `density`, `temperature` or
  `velocity` with another type is refused with a clear error. Only the first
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
  round-trip, the independent OpenVDB-rs writer, velocity round-trip, real Zip
  and Blosc compression flags and round-trip, a 160^3 write and read, a
  chunked 300^3 write and read past the old 256 limit, chunked slab-order and
  velocity errors, level-set read (primary and beside density), the samples and
  the 512 refusal.
- `crates/openember-cli/tests/vdb.rs` covers the CLI JSON and text output,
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
