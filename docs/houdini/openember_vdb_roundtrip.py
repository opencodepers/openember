#!/usr/bin/env python3
"""Read an OpenEmber VDB sequence in Houdini and write it back out.

Run under Houdini's hython or Python Shell:

  hython docs/houdini/openember_vdb_roundtrip.py \
    --dir out/fireball --prefix fireball --start 0 --end 2 --padding 4 \
    --out houdini_check --save-hip houdini_check/openember_roundtrip.hip

The script creates a File SOP (VDB mode) for each numbered file, records the
grid names, classes, value types, active dimensions, voxel size and bounds,
writes a JSON report, exports the grids back through a Geometry ROP as
roundtrip_0000.vdb, roundtrip_0001.vdb, ... and saves a .hip.
"""

import argparse
import json
import os
import sys
import traceback

EXPECTED = ("density", "temperature", "fuel", "velocity")


def fail(message):
    sys.stderr.write("openember_vdb_roundtrip: %s\n" % message)
    raise SystemExit(2)


def parse_args():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dir", help="folder holding the numbered .vdb files")
    parser.add_argument("--prefix", default="fireball", help="file prefix before the digits")
    parser.add_argument("--start", type=int, default=0, help="first frame number")
    parser.add_argument("--end", type=int, default=2, help="last frame number, inclusive")
    parser.add_argument("--padding", type=int, default=4, help="digits in the frame number")
    parser.add_argument("--file", help="one .vdb file or a template with the {frame} token")
    parser.add_argument("--out", default="houdini_check", help="report and round-trip export folder")
    parser.add_argument("--save-hip", help="path of the .hip to save")
    parser.add_argument("--fps", type=float, default=60.0, help="scene fps for the sequence")
    return parser.parse_args()


def sequence_files(args):
    if args.file:
        if "{frame}" in args.file:
            template = args.file
            files = [
                template.replace("{frame}", ("%0*d" % (args.padding, frame)))
                for frame in range(args.start, args.end + 1)
            ]
        else:
            files = [args.file]
            template = args.file
        return template, files
    if not args.dir:
        fail("give --dir with --prefix, or --file")
    if args.end < args.start:
        fail("--end must not be before --start")
    folder = os.path.abspath(args.dir)
    # The template placeholder is filled per frame when Houdini reads with an
    # explicit file; Houdini's own $F4 sequence pattern can be used instead
    # when the File SOP is driven by the timeline.
    template = os.path.join(folder, args.prefix + "_{frame}.vdb")
    files = [
        os.path.join(folder, args.prefix + "_%0*d.vdb" % (args.padding, frame))
        for frame in range(args.start, args.end + 1)
    ]
    missing = [path for path in files if not os.path.isfile(path)]
    if missing:
        fail("missing frame file: %s" % missing[0])
    return template, files


def as_xyz(value):
    """Turns a Houdini vector, tuple or float into three floats."""
    if isinstance(value, (int, float)):
        return [float(value)] * 3
    try:
        return [float(value[0]), float(value[1]), float(value[2])]
    except Exception:
        try:
            return [float(value.x()), float(value.y()), float(value.z())]
        except Exception:
            return None


def prim_name(prim):
    for key in ("name", "gridname"):
        try:
            return str(prim.attribValue(key))
        except Exception:
            pass
    try:
        return str(prim.name())
    except Exception:
        return "prim_%d" % prim.number()


def prim_record(hou, prim):
    """One record for a VDB or volume primitive."""
    is_vdb = isinstance(prim, getattr(hou, "VDB", ()))
    record = {
        "name": prim_name(prim),
        "kind": "VDB" if is_vdb else type(prim).__name__,
        "class": None,
        "value_type": None,
        "resolution": None,
        "active_voxels": None,
        "voxel_size": None,
        "bbox_min": None,
        "bbox_max": None,
    }
    try:
        value = prim.intrinsicValue("vdb_class")
        record["class"] = value if isinstance(value, str) else str(value)
    except Exception:
        record["class"] = "level set" if not is_vdb else "fog volume"
    try:
        value = prim.intrinsicValue("vdb_value_type")
        record["value_type"] = value if isinstance(value, str) else str(value)
    except Exception:
        pass
    try:
        record["resolution"] = [int(v) for v in prim.resolution()]
    except Exception:
        pass
    try:
        record["active_voxels"] = int(prim.intrinsicValue("activevoxelcount"))
    except Exception:
        try:
            record["active_voxels"] = int(prim.intrinsicValue("active_voxel_count"))
        except Exception:
            pass
    try:
        record["voxel_size"] = as_xyz(prim.intrinsicValue("voxelsize"))
    except Exception:
        try:
            record["voxel_size"] = as_xyz(prim.voxelSize())
        except Exception:
            pass
    try:
        box = prim.boundingBox()
        record["bbox_min"] = as_xyz(box.minvec())
        record["bbox_max"] = as_xyz(box.maxvec())
    except Exception:
        pass
    return record


def inspect_file(hou, file_sop, frame, path):
    file_sop.parm("file").set(path)
    file_sop.cook(force=True)
    geometry = file_sop.geometry()
    grids = []
    for prim in geometry.prims():
        if isinstance(prim, getattr(hou, "VDB", ())) or type(prim).__name__ in (
            "VDB",
            "Volume",
        ):
            grids.append(prim_record(hou, prim))
    world_min = None
    world_max = None
    try:
        box = geometry.boundingBox()
        world_min = as_xyz(box.minvec())
        world_max = as_xyz(box.maxvec())
    except Exception:
        pass
    return {
        "frame": frame,
        "file": path,
        "grids": [record["name"] for record in grids],
        "grid_inventory": grids,
        "world_bbox_min": world_min,
        "world_bbox_max": world_max,
    }


def main():
    args = parse_args()
    try:
        import hou
    except ImportError:
        fail("this script must run under Houdini's hython or Python Shell (no hou module)")
    template, files = sequence_files(args)
    out = os.path.abspath(args.out)
    os.makedirs(out, exist_ok=True)
    # Clear the untitled session so the nodes start from a clean scene.
    try:
        hou.hipFile.clear(suppress_save_prompt=True)
    except Exception:
        pass
    try:
        hou.setFps(args.fps)
    except Exception:
        pass

    obj = hou.node("/obj")
    if obj is None:
        fail("Houdini has no /obj context; run this in a Geometry session")
    geo = obj.createNode("geo", "openember_roundtrip")
    file_sop = geo.createNode("file", "openember_import")
    file_sop.parm("file").set(template)
    # File SOP loadtype: newer Houdini versions have a VDB entry. Older ones
    # read .vdb by extension when left on Automatic, so a missing menu or
    # token is not an error.
    try:
        if file_sop.parm("loadtype") is not None:
            file_sop.parm("loadtype").set("vdb")
    except Exception:
        pass

    report = {
        "houdini_version": hou.applicationVersionString(),
        "template": template,
        "files": files,
        "expected_grids": list(EXPECTED),
        "frames": [],
        "roundtrip_files": [],
        "errors": [],
    }
    for index, path in enumerate(files):
        frame = args.start + index
        try:
            record = inspect_file(hou, file_sop, frame, path)
            report["frames"].append(record)
            names = ", ".join(record["grids"]) if record["grids"] else "(none)"
            print("frame %d %s: %s" % (frame, os.path.basename(path), names))
            for grid in record["grid_inventory"]:
                print(
                    "  %-12s %-8s %-10s res=%s voxels=%s voxel=%s bounds=%s..%s"
                    % (
                        grid["name"],
                        grid["kind"],
                        grid["class"],
                        grid["resolution"],
                        grid["active_voxels"],
                        grid["voxel_size"],
                        grid["bbox_min"],
                        grid["bbox_max"],
                    )
                )
            missing = [name for name in EXPECTED if name not in record["grids"]]
            if missing:
                report["errors"].append(
                    "frame %d is missing grids: %s" % (frame, ", ".join(missing))
                )
        except Exception as error:
            report["errors"].append(
                "frame %d failed: %s\n%s" % (frame, error, traceback.format_exc())
            )

    # Export the last cooked grids back out as a VDB sequence.
    try:
        rop = geo.createNode("rop_geometry", "openember_export")
        rop.parm("soppath").set(file_sop.path())
        pattern = os.path.join(out, "roundtrip_$F4.vdb")
        rop.parm("sopoutput").set(pattern)
        try:
            rop.parm("filemode").set("w")
        except Exception:
            pass
        # cook the File SOP at every frame before rendering the ROP range.
        for index, path in enumerate(files):
            file_sop.parm("file").set(path)
            file_sop.cook(force=True)
            rop.render(frame_range=(args.start + index, args.start + index, 1))
        for index in range(len(files)):
            produced = os.path.join(out, "roundtrip_%04d.vdb" % (args.start + index))
            if os.path.isfile(produced):
                report["roundtrip_files"].append(
                    {"frame": args.start + index, "file": produced, "bytes": os.path.getsize(produced)}
                )
            else:
                report["errors"].append("Geometry ROP did not write %s" % produced)
    except Exception as error:
        report["errors"].append(
            "round-trip export failed: %s\n%s" % (error, traceback.format_exc())
        )

    report_path = os.path.join(out, "houdini_roundtrip.json")
    with open(report_path, "w") as handle:
        json.dump(report, handle, indent=2)
        handle.write("\n")
    print("report: %s" % report_path)

    hip_path = args.save_hip or os.path.join(out, "openember_roundtrip.hip")
    try:
        hip_path = os.path.abspath(hip_path)
        parent = os.path.dirname(hip_path)
        if parent:
            os.makedirs(parent, exist_ok=True)
        hou.hipFile.save(hip_path)
        print("hip: %s" % hip_path)
    except Exception as error:
        report["errors"].append("could not save hip: %s" % error)

    if report["errors"]:
        for error in report["errors"]:
            sys.stderr.write("openember_vdb_roundtrip: %s\n" % error)
        raise SystemExit(1)


if __name__ == "__main__":
    main()
