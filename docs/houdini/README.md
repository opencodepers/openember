# Houdini round trip kit

This folder is the Houdini side of the OpenEmber OpenVDB round trip. Houdini
is not installed on the Linux build machine, so the kit is shipped for Cudic to
run on a machine with Houdini 20.5 or later. Until it is run there, the
Houdini box on the roadmap stays unticked and OpenEmber makes no Houdini
claim.

Files:

- `openember_vdb_roundtrip.py`: reads an OpenEmber `.vdb` sequence in Houdini,
  records grid names, classes, value types, dimensions, voxel size and bounds
  for every frame, writes the records to `houdini_roundtrip.json`, then writes
  the grids back out as a VDB sequence with a Geometry ROP and saves a `.hip`.
- `HIP_NOTE.md`: what the saved `.hip` contains and how to wire the imported
  VDB into Pyro by hand.

## 1. Export a sequence from OpenEmber

Use a scene whose name becomes the file prefix, so a scene named `fireball`
writes `fireball_0000.vdb`, `fireball_0001.vdb`, and so on:

```sh
openember-cli export vdb fireball.json \
  --frames 0..2 --fields density,temperature,fuel,velocity \
  --out out/fireball --json
```

The destination is a folder. Files land directly in it as
`<scene_stem>_<frame:04>.vdb`. All four grids carry the scene voxel size and
uniform scale transform in every file:

| Grid | Type | Class |
| --- | --- | --- |
| `density` | `Tree_float_5_4_3` | fog volume |
| `temperature` | `Tree_float_5_4_3` | fog volume |
| `fuel` | `Tree_float_5_4_3` | fog volume |
| `velocity` | `Tree_vec3s_5_4_3` | unknown |

Read one frame back in OpenEmber to get the numbers to compare against:

```sh
openember-cli vdb read out/fireball_0000.vdb --json
```

## 2. Read the sequence in Houdini

Open a Houdini Terminal (or `hython`) in the OpenEmber checkout and run:

```sh
hython docs/houdini/openember_vdb_roundtrip.py \
  --dir out/fireball --prefix fireball --start 0 --end 2 --padding 4 \
  --out houdini_check --save-hip houdini_check/openember_roundtrip.hip
```

The script:

1. Creates `/obj/openember_roundtrip` with a File SOP named
   `openember_import`, in VDB load mode when the File SOP offers that menu.
   It sets the File SOP to each numbered file in turn, cooks it, and inspects
   every VDB primitive: grid name, `vdb_class`, `vdb_value_type`, active
   resolution, `voxelsize`, active-voxel bounding box and the world bounding
   box. It also lists the grids it found and reports a missing grid as an
   error.
2. Writes `houdini_roundtrip.json` into `--out` with one record per frame:
   `frame`, `file`, `grids` (the list above), and `grid_inventory` (the grids
   the file actually contained).
3. Creates a Geometry ROP `openember_export` under the same geometry and
   writes the cooked grids back out as `roundtrip_0000.vdb`,
   `roundtrip_0001.vdb`, ... into `--out`. The ROP uses the imported File SOP
   as its source and `$F4` in its output path.
4. Saves the session as the `.hip` given by `--save-hip`.

Compare every frame's record with `openember-cli vdb read <file> --json` from
the matching source file:

- grid names: `density`, `temperature`, `fuel`, `velocity`;
- grid class: `fog volume` for the three scalar grids;
- value type: `float` for the scalar grids and `vec3s` for velocity;
- dimensions: the OpenVDB file extent (`grid.size`, for example `32, 32, 32`)
  and the active-voxel box from `vdb read` (`bbox_min` and `bbox_max` plus one
  on the maximum, since the VDB read-back box is exclusive);
- voxel size: `grid.cell_size` in metres on every axis;
- bounds: `file_bbox_min` / `file_bbox_max` against the Houdini world bounding
  box of the VDB primitives.

The first run also shows the numbers in plain text. Record the run's numbers
in `docs/VDB.md` before ticking the Houdini box on the roadmap.

### File Cache and Pyro reads

`openember_import` is a normal SOP that outputs VDB primitives. To play the
sequence through the SOP network, append a File Cache SOP (or point a File SOP
at the generated `roundtrip_$F4.vdb` cache) and scrub the Houdini timeline; the
sequence numbers line up with Houdini frames because the File SOP is set to
the numbered file for each frame.

To read the volume in Pyro, append a Pyro Source SOP to `openember_import`,
turn on sourcing for the `density`, `temperature` and `fuel` volumes, and
connect it to the Pyro Source input of a Pyro Solver. Velocity is a vector VDB
and can be sourced as velocity in the same way. The script leaves the nodes in
the saved `.hip` so these steps take one drag in the network editor.

## 3. Import the Houdini export back into OpenEmber

After the script finishes, the re-exported sequence is in `houdini_check`:

```sh
# inspect one frame and every frame of the returned sequence
openember-cli import vdb houdini_check/roundtrip_0000.vdb --json
openember-cli import vdb houdini_check/roundtrip_0000.vdb \
  --sequence --frames 0..2 --source density \
  --remap density=temperature,resample=trilinear --composite max --json

# add it to a project with the same transform as the export
openember-cli import vdb houdini_check/roundtrip_0000.vdb \
  --project scene.ember --sequence --frames 0..2 \
  --source density --remap density=temperature,resample=trilinear \
  --composite max --json
```

Check that `grid.size`, `grid.cell_size`, `source_grid`, `stats`,
`minimum`, `maximum` and the sequence frame range match the original file,
then open the project in the app and scrub the timeline. The frames must line
up with the frame numbers in `houdini_roundtrip.json` and the volume must sit
at the same place in the box as the OpenEmber export.

## Notes

- The script needs Houdini's `hou` module and must run under `hython` or
  Houdini's Python Shell, not system Python.
- Houdini 20.5 reads the uncompressed `none` OpenVDB files OpenEmber writes by
  default. If a different Houdini version refuses a file, export with
  `--compression blosc` or `--compression zip` and note the version.
- Keep the source files and `houdini_roundtrip.json` together in the report so
  the comparison numbers can be rechecked.
