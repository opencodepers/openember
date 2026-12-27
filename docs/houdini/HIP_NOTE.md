# `.hip` note

`openember_vdb_roundtrip.py --save-hip <path>` saves a `.hip` that contains:

- `/obj/openember_roundtrip`: a Geometry object.
  - `openember_import`: a File SOP in VDB load mode, left pointing at the last
    source frame it read.
  - `openember_import` is the node to copy into a Pyro network: append a Pyro
    Source SOP and enable `density`, `temperature` and `fuel` (and `velocity`
    if wanted), or append a File Cache SOP to work with the cached sequence.
- `/out/openember_export`: a Geometry ROP whose `soppath` is
  `/obj/openember_roundtrip/openember_import` and whose output is
  `roundtrip_$F4.vdb` in the report folder. Its `.vdb` output is the sequence
  the script asks OpenEmber to read back.

Open the saved `.hip` in Houdini to inspect or continue the session. The
script does not modify Houdini preferences, shelves or the user's existing
files; it clears the current untitled session before building the nodes.
