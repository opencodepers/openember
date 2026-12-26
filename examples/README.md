# Example volumes

Three small real OpenVDB files show what OpenEmber reads and writes.

## `plume.vdb` (593,167 bytes)

Two 32-bit float grids, `density` and `temperature` (class `fog volume`, type
`Tree_float_5_4_3`), on a 32 x 32 x 32 grid with a cell size of 0.0675 m (a
2.16 m box). The fields are an analytic plume: density rises from the base,
temperature is hot inside the core, and both fade with height. It is written
by the compact uncompressed float 5-4-3 writer in
`crates/openember-io/src/vdb.rs` (one 32^3 node and one 16^3 node, version 224).

## `velocity.vdb` (1,053,365 bytes)

Three grids: `density`, `temperature` and a 32-bit vector `velocity` grid
(type `Tree_vec3s_5_4_3`, class `unknown`, vector type `contravariant
relative`) on a 24 x 24 x 24 grid with a cell size of 0.09 m (a 2.16 m box).
The velocity curls around the plume axis and rises with the smoke; density and
temperature are nonzero in the same core. `vdb read examples/velocity.vdb
--json` reports velocity min/max, min/max speed and nonzero cells, and `--out`
writes the `velocity` array for `vdb write` to round-trip.

## `levelset.vdb` (112,555 bytes)

One 32-bit float level-set grid named `levelset` (class `level set`, type
`Tree_float_5_4_3`) on a 32 x 32 x 32 grid with a cell size of 0.0625 m (a
2.0 m box). It is a signed distance field of a sphere: negative inside, zero
at the surface, positive outside, stored with Blosc compression. It is
read-only in OpenEmber: `vdb read` decodes it as the primary scalar and reports
class `level set`; `vdb write` does not write level-set grids.

## Commands

```sh
openember-cli vdb read examples/plume.vdb --json
openember-cli vdb read examples/velocity.vdb --out velocity.json --json
openember-cli vdb write velocity.json --out copy.vdb --compression blosc --json
openember-cli vdb read examples/levelset.vdb --json
```

The two new samples are produced by the ignored test
`write_examples` in `crates/openember-io/tests/vdb_roundtrip.rs`:

```sh
cargo test -p openember-io --test vdb_roundtrip write_examples -- --ignored
```

`examples/velocity.vdb` was opened in Blender 4.5.3 LTS and read by portable OpenVDB 14.0.0 Python in 0.32.0 with matching counts and bounds; Houdini was not tested. The three scenes in `samples/vdb/` are also read by Blender 4.5.3 LTS.
