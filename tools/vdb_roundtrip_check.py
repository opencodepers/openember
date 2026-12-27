#!/usr/bin/env python3
"""Read an OpenVDB file with OpenVDB Python and, inside Blender, with
Blender's bundled OpenVDB and Volume object importer.

OpenVDB 14.0.0 Python:
    python tools/vdb_roundtrip_check.py file.vdb --out openvdb14.json

Blender 4.5.3 LTS:
    blender --background --python tools/vdb_roundtrip_check.py -- \
        file.vdb --compare openvdb14.json --out blender.json

The output is one JSON object: grid names, types and classes, full grid
dimensions, voxel size, active-voxel count and bounding box, value ranges and
(the Blender run) the imported VOLUME object's dimensions. `--compare` checks
that two runs saw the same grids and values.
"""

import argparse
import json
import os
import sys


def grid_rows(path):
    import openvdb

    try:
        import numpy as np
    except ImportError:  # pragma: no cover - both proof runtimes have numpy
        np = None

    grids, _file_meta = openvdb.readAll(path)
    rows = []
    for grid in grids:
        meta = dict(grid.metadata)
        name = meta.get("name", getattr(grid, "name", ""))
        low = tuple(int(v) for v in meta.get("file_bbox_min", (0, 0, 0)))
        high = tuple(int(v) for v in meta.get("file_bbox_max", (0, 0, 0)))
        dims = [high[axis] - low[axis] + 1 for axis in range(3)]
        voxel = [float(v) for v in grid.transform.voxelSize()]
        active_bbox = grid.evalActiveVoxelBoundingBox()
        row = {
            "name": name,
            "type": type(grid).__name__,
            "class": grid.gridClass,
            "dimensions": dims,
            "voxel_size": voxel,
            "active_voxels": int(grid.activeVoxelCount()),
            "active_bbox_min": [int(v) for v in active_bbox[0]],
            "active_bbox_max": [int(v) for v in active_bbox[1]],
            "compression": meta.get("file_compression", "unknown"),
        }
        if np is not None:
            if row["type"] == "Vec3SGrid":
                array = np.zeros(tuple(dims) + (3,), dtype=np.float32)
                grid.copyToArray(array)
                flat = array.reshape(-1, 3)
                row["min"] = [float(v) for v in flat.min(axis=0)]
                row["max"] = [float(v) for v in flat.max(axis=0)]
                row["nonzero_cells"] = int(np.count_nonzero(np.any(flat != 0.0, axis=1)))
            else:
                array = np.zeros(tuple(dims), dtype=np.float32)
                grid.copyToArray(array)
                row["min"] = float(array.min())
                row["max"] = float(array.max())
                row["nonzero_cells"] = int(np.count_nonzero(array))
        else:
            low_value, high_value = grid.evalMinMax()
            row["min"] = [float(v) for v in low_value] if row["type"] == "Vec3SGrid" else float(low_value)
            row["max"] = [float(v) for v in high_value] if row["type"] == "Vec3SGrid" else float(high_value)
        rows.append(row)

    return {
        "file": os.path.basename(path),
        "bytes": os.path.getsize(path),
        "openvdb": {
            "library_version": list(openvdb.LIBRARY_VERSION),
            "file_format_version": int(openvdb.FILE_FORMAT_VERSION),
            "python": sys.version.split()[0],
        },
        "grids": rows,
    }


def blender_rows(path):
    try:
        import bpy
    except ImportError:
        return None

    import openvdb

    before = {obj.name for obj in bpy.data.objects}
    result = bpy.ops.object.volume_import(filepath=path)
    volumes = [
        obj
        for obj in bpy.context.scene.objects
        if obj.type == "VOLUME" and obj.name not in before
    ]
    volume = volumes[0] if volumes else None
    return {
        "blender_version": bpy.app.version_string,
        "blender_build_hash": bpy.app.build_hash.decode()
        if isinstance(bpy.app.build_hash, bytes)
        else str(bpy.app.build_hash),
        "openvdb_library_version": list(openvdb.LIBRARY_VERSION),
        "volume_import_result": sorted(result),
        "volume_object": volume.name if volume else None,
        "volume_dimensions": [float(v) for v in volume.dimensions] if volume else None,
    }


def close(left, right, tolerance=1.0e-5):
    if isinstance(left, list) and isinstance(right, list):
        return len(left) == len(right) and all(
            close(a, b, tolerance) for a, b in zip(left, right)
        )
    if isinstance(left, (int, float)) and isinstance(right, (int, float)):
        return abs(float(left) - float(right)) <= tolerance * max(
            1.0, abs(float(left)), abs(float(right))
        )
    return left == right


def compare(first, second):
    problems = []
    first_grids = {row["name"]: row for row in first["grids"]}
    second_grids = {row["name"]: row for row in second["grids"]}
    if sorted(first_grids) != sorted(second_grids):
        problems.append(
            "grid names differ: %s against %s"
            % (sorted(first_grids), sorted(second_grids))
        )
    for name in sorted(set(first_grids) & set(second_grids)):
        a = first_grids[name]
        b = second_grids[name]
        for key in ("type", "class", "dimensions", "voxel_size", "active_voxels"):
            if not close(a.get(key), b.get(key)):
                problems.append("%s %s differs: %r against %r" % (name, key, a.get(key), b.get(key)))
        for key in ("active_bbox_min", "active_bbox_max", "min", "max"):
            if not close(a.get(key), b.get(key)):
                problems.append("%s %s differs: %r against %r" % (name, key, a.get(key), b.get(key)))
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", help="OpenVDB file to check")
    parser.add_argument("--out", help="write the JSON result to this path")
    parser.add_argument(
        "--compare",
        help="earlier JSON result to compare grid names, sizes and values with",
    )
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else None)

    path = os.path.abspath(args.file)
    result = grid_rows(path)
    blender = blender_rows(path)
    if blender is not None:
        result["blender"] = blender
    if args.compare:
        with open(args.compare, encoding="utf-8") as handle:
            earlier = json.load(handle)
        problems = compare(earlier, result)
        result["comparison"] = {
            "against": os.path.basename(args.compare),
            "matches": not problems,
            "problems": problems,
        }
    text = json.dumps(result, indent=2)
    print(text)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
    if args.compare and not result["comparison"]["matches"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
