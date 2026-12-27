# Dynamic simulation: domains

Version 0.44.0 turned the Simulation node into an ordered list of simulation
domains; v0.45.0 gives every domain its own solver tuning (see
[docs/SOLVERS.md](SOLVERS.md)). Each domain has its own grid and settings, every enabled domain
advances in one frame step, and the viewport shows one domain, the composite or
all domains as bounding boxes. Old `.ember` projects load silently with one
`Main` domain copied from the node they were saved with.

## The domain list

A `SimulationParams` node carries `domains: Vec<SimDomain>` in list order.
Every domain stores:

| Field | Meaning |
| --- | --- |
| `name` | Name in the Domains list and the viewport picker. |
| `resolution` | Cells on one axis of the domain grid, clamped to 8-256. |
| `voxel_size` | Edge of one cell in metres. Changing `resolution` recomputes it from 2.16 / resolution; it can also be set by hand. |
| `bounds_min`, `bounds_max` | The domain box in normalised scene space (0-1 on each axis). Moveable per domain; the composite samples the domain only inside this box. |
| `step_scale` | Multiplier on the node's time step for this domain, 0.05-8. |
| `substeps` | Substeps per frame for this domain, 1-16. |
| `projection` | Projection quality preset: `fast` (6 iterations, 1 sweep), `balanced` (20, default, 2 sweeps) or `quality` (64 iterations, 0.9 relaxation, 4 sweeps). Old `accurate` files load as Quality. |
| `pressure_iterations` | Pressure iteration count for the domain, 1-128. The preset writes the starting value; the user edit stays. |
| `projection_relax` | Relaxation per Jacobi sweep, 0.1-1.0. |
| `advection` | `semi-lagrangian` (default) or limited `mac-cormack`. |
| `subgrid_strength` | Seeded curl-noise strength, 0-2; zero skips the pass. |
| `subgrid_scale` | First-octave wavelength in cells, 0.1-4. |
| `subgrid_octaves` | Number of curl-noise octaves, 1-4. |
| `enabled` | False skips the domain in both the step and the composite. |
| `blend` | How the domain combines with the result of the domains before it: `replace`, `add`, `max` or `over`. |
| `seed` | Turbulence and ignition seed; 0 inherits the node's `turbulence_seed`. |

The default node has one `Main` domain on the full box. Removing the last
domain is refused; every node keeps at least one.

## Runtime

`openember_core::DomainRuntime` owns the solvers, the per-domain volume
buffers and the composite buffer for one Simulation node.

- **Step order is cheap to expensive.** Enabled domains sort by
  `resolution³ × substeps`, with the list index breaking ties. Every enabled
  domain advances once in a frame step; a disabled domain does neither.
- **Deterministic.** Each domain starts from a deterministic ignition puff
  derived from its seed, its grid and its list index. With the same node
  parameters, seed and step count, every domain produces the same voxel bits
  on every run.
- **Cached allocations.** Solvers and fields live across steps. A domain whose
  grid, seed, resolution, substeps, projection and step scale did not change
  reuses its solver and volume; a parameter edit on the same grid keeps its
  smoke. The composite buffer is reused unless the main grid changes, and
  compositing samples every domain directly into that buffer in one pass, with
  no per-domain temporary grid.
- **Dead work skipped.** A domain whose fields are all zero does not run its
  solver. The CPU solver also skips a substep that is an exact identity: all
  fields zero, no fuel, no turbulence, wind, ambient temperature, sub-grid
  turbulence, solids or graph hook. The clock and substep count still advance,
  so the next real step is bit-identical to a full solve.

The CPU solver keeps its existing slab-parallel passes (advection and the
pressure solve). The relaxation pass (cooling, dissipation, damping) and the
non-finite field sanitise now also split into z slabs, with a single loop on
small grids or one worker. Every cell of a slab is independent, so the bits do
not change; the golden hashes, `cpu_solver` sums, worker-count equality tests
and the allocation tests prove it.

## Blending and the composite

The composite is built from the enabled domains in list order. The first
enabled domain always replaces the empty field, whatever its blend mode says.
Every later enabled domain blends over the result so far:

- `replace`: the domain value replaces the composite inside its bounds and
  clears the composite where it has no bounds. Use it to reset the image with
  a later domain.
- `add`: per-cell sum of density, temperature and velocity.
- `max`: per-cell maximum of density, temperature and velocity.
- `over`: alpha blend by the domain's density (`alpha = clamp(density, 0, 1)`);
  density sums as `sample + previous × (1 − alpha)`, temperature and velocity
  lerp by the same alpha.

Changing the list order changes the image whenever the domains differ or a
later domain uses `replace`, `add`, `max` or `over` over a non-empty earlier
result. The test `the_composite_order_changes_the_image` builds the same two
domains in both orders and asserts the composite density differs.

## Node Details and the viewport

The Simulation node keeps the EmberGen tab set: **Domain**, **Simulation**,
**Time Control**, **Solver**, **Combustion**, **Dissipation**, **Diffusion**,
**Vorticity**, **Force**, **Wind**, **Shredding** and **Mask**. The **Domain**
tab opens on the Domains list:

- **Add** (`plus` Octicon) appends a new enabled domain with `Add` blend.
- **Duplicate** (`copy` Octicon) copies the selected domain after itself.
- **Remove** (`trash` Octicon) deletes the selected domain; the last one stays.
- **Move up / down** (`arrow-up` / `arrow-down` Octicons) reorder the list.
- Each row has an enabled checkbox, the domain name and a summary of its
  resolution and blend mode. Click a row to select it and edit its rows:
  name, enabled, resolution, voxel size, bounds min/max, step scale, substeps,
  projection preset, blend mode and seed.
- A **Viewport** row mirrors the picker: `Composite`, one button per domain,
  or `Boxes`.

The viewport picker sits at the top left under the pass tabs. **Composite**
shows the blended result of every enabled domain in list order; a domain
button shows that domain alone; **Boxes** shows no volume and draws every
domain as a box in the Scene overlays (disabled domains muted, the picked one
brighter). The Domain tab also shows the per-field extra grids of the node,
which are unchanged.

## Build a two-grid scene

In the app:

1. Pick the **Simulation** node and open the **Domain** tab.
2. Click **plus** to add a second domain. Name it `Embers`, set its resolution
   to 16, its bounds to min `0.28, 0.10, 0.28` and max `0.72, 0.86, 0.72`, and
   set its blend to `Add`.
3. Select the first domain, name it `Core`, set its resolution to 24 and its
   bounds to min `0.16, 0.04, 0.16` and max `0.84, 0.96, 0.84`.
4. Leave the viewport picker on **Composite** and press play or step. Switch
   the picker to `Core` or `Boxes` to see one domain or the domain boxes, and
   use the arrow buttons to swap the two domains and see the composite order
   change.
5. Save the `.ember` project; both domains reopen with the file.

From the CLI (MCP tools take the same arguments):

```sh
openember-cli domains set scene.ember \
  0.name=Core 0.resolution=24 \
  0.bounds_min=0.16,0.04,0.16 0.bounds_max=0.84,0.96,0.84 \
  add=Embers 1.resolution=16 1.blend=add \
  1.bounds_min=0.28,0.10,0.28 1.bounds_max=0.72,0.86,0.72 \
  1.step_scale=1.2 1.projection=fast 1.seed=29
openember-cli domains list scene.ember --json
openember-cli domains set scene.ember --order 1,0   # change the composite order
```

The same edits are available as `domains set` assignments
(`add=Name`, `remove=index`, `duplicate=index`, `move=from:to`, `order=i,j,k`)
or flags (`--add`, `--remove`, `--duplicate`, `--move`, `--order`,
`--out <path>`). `domains list` and `domains set` are both MCP tools from the
shared command table; see [MCP.md](MCP.md).

## Project format and migration

`.ember` format version 6 adds the ordered `domains` list on every Simulation
node. A version 5 or older project (or an older bare `.oeg` document, or a
legacy scene's preset graph) has no `domains` field; loading it writes one
`Main` domain from that node's `grid_resolution`, `substeps` and projection
preset, and the next save writes version 6 with the full list. No old field is
removed and no look or solver default changes. Existing projects without a
domain edit therefore still step on the main GPU solver as before.

## Tests

- `crates/openember-core/src/domains.rs`: step order, disabled skip, seed
  determinism, seed difference, composite order changing the image, every
  blend mode running and differing, composite buffer reuse, blend name round
  trip.
- `crates/openember-graph/tests/domains.rs`: default `Main`, add / remove /
  duplicate / move controls, field clamps and presets, `.ember` save/load and
  reopen round trip, old version 5 project migration, old bare document
  migration.
- `crates/openember-cli/tests/domains.rs`: `domains list` text and JSON, every
  field through `domains set`, add / duplicate / move / remove / reorder,
  flags and `--out`, and bad input errors.
- `crates/openember-core/tests/cpu_solver.rs`: dead zero step identity and
  clock, determinism, worker-count bit equality and slab finiteness.
- `crates/openember-app/src/domain_panel.rs`: the list controls.

The golden look hash `0x48a7b2e9b41e16c4` and full hash
`0xef27bc9c0005b1fe` are unchanged at defaults.

## Still open

Real hardware GPU frame times, 256³ at 30 fps and 512³ hardware runs were not
measured. All captures and the ABBA benchmark used software Vulkan (llvmpipe)
on a shared cloud VM; see [PERFORMANCE.md](PERFORMANCE.md).
