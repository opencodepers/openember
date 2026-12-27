# VDB sample pack

Three small OpenVDB scenes written by OpenEmber's own writer with no
compression. Regenerate them with
`cargo test -p openember-io --test v032_vdb_samples write_samples -- --ignored`.
Check them with `openember vdb read <file>` or load them in Blender.

- `candle_32.vdb` — 32³, cell size 0.02, 405,945 bytes: a 32³ candle flame with a teardrop density field (10,240 active voxels, 0..0.8467) and a hot temperature core (11,264 active voxels, 0..4.1517), no velocity grid.
- `plume_48.vdb` — 48³, cell size 0.025, 1,329,667 bytes: a 48³ twisting smoke plume with density (11,004 active voxels, 0..0.9841), temperature (11,004 active voxels, 0..1.5873) and rising, swirling velocity (10,915 active voxels, x -0.5389..0.4386, y 0.36..1.26, z -0.4342..0.5904).
- `sequence/fireball_0000.vdb`, `fireball_0001.vdb`, `fireball_0002.vdb` — three 32³ frames of the built-in `assets/samples/fireball.ember` at 0.0675 m voxel size, each with `density`, `temperature`, `fuel` and `velocity` grids (1,377,281 / 1,377,281 / 1,481,777 bytes; 560 / 1,442 / 3,118 active voxels on the three scalar grids). Used as the v0.50.0 sequence import sample and captures; read back frame by frame with OpenVDB 14.0.0 Python and Blender 4.5.3 LTS in `docs/VDB.md`.
- `vortex_32.vdb` — 32³, cell size 0.03, 1,021,484 bytes: a 32³ vortex smoke ring with density (2,752 active voxels, 0.0010..0.9216), temperature (2,752 active voxels, 0.0025..2.4534) and tangential velocity (2,688 active voxels, x ±0.8992, y 0.0028..0.2425, z ±0.8992).

All three read back with the same grid metadata, active voxel counts and value
ranges in OpenEmber's reader, portable Blender 4.5.3 LTS and OpenVDB 14.0.0
Python; see `docs/VDB.md` and
`docs/releases/v0.32.0.md`.
