# Curl-noise Turbulence Force controls (v0.53.0)

The Force node with kind `turbulence` is labelled **Turbulence Force** in the
graph and inspector. Its **General** tab shows:

| Row | Field | Meaning |
| --- | --- | --- |
| Strength | `strength` | Force strength in metres per second squared |
| Frequency (1/m) | `frequency` | Spatial frequency in cycles per metre; 0.01 to 100 in the panel. Older files store `scale` in metres; when `frequency` is 0, `scale` is used (1/scale cycles per metre) |
| Time scale | `time_scale` | Multiplies the evolution speed, default 1.0 |
| Animated | `animated` | Default on. Off freezes the seeded curl-noise field at time zero for a steady field |
| Octaves | `octaves` | 1 to 4 |
| Seed | `seed` | Random seed |

The compiled force uses `scale = 1 / frequency` when frequency is above zero and
`speed = speed * time_scale` (zero when Animated is off), so the same curl-noise
function reaches the CPU fallback, GPU force pass and particle force math.

On the Simulation node the built-in turbulence field also takes frequency in
cycles per cell (default 0.25), octaves (default 2) and time scale (default
1.0), shown in the Shredding tab, saved in `.ember` scene fields and set by the
CLI flags `--turbulence-field-strength`, `--turbulence-field-frequency`,
`--turbulence-field-octaves`, `--turbulence-field-seed` and
`--turbulence-field-time-scale` (also on MCP `run`, `step` and `benchmark`).
The default frequency and octaves keep the exact seeded lattice older releases
used.

# Turbulence presets and the noise library

OpenEmber ships nine named turbulence profiles in
`crates/openember-graph/src/turbulence.rs`. Each profile writes real solver
fields — no row is stored without a consumer. Pick a profile in the node
details panel and the graph takes its shape at once.

## Where to find it

- **Simulation node → Shredding tab.** The **Turbulence library** dropdown
  sits above the Turbulence row. A pick writes the Simulation node's
  `turbulence`, `vorticity_confinement`, `confinement`, `wind`,
  `velocity_damping`, `subgrid_strength`, `subgrid_scale` and
  `turbulence_seed`, and also writes every Turbulence Force node wired into
  the graph.
- **Force node (mode Turbulence) → General tab.** The same dropdown sits at
  the top. A pick writes the Simulation node too, so the solver noise and the
  force noise move together.

The force nodes keep their box, position and channel mask, so a mask stays in
force after a library pick. Other Force modes (wind, vortex, drag and so on)
are left alone. The selected profile name is remembered in the window while
the app runs; every applied value saves in `.ember` through the node
parameters, and Undo steps back over a pick on the Simulation node.

## The profiles

| Id | Name | Motion | Turbulence | Vorticity | Confinement | Wind (m/s) | Force strength | Noise scale (m) | Speed | Octaves |
| --- | --- | --- | ---: | ---: | ---: | --- | ---: | ---: | ---: | ---: |
| `calm` | Calm | Still air with the faintest drift | 0.12 | 0.6 | 0.2 | (0, 0, 0) | 0.2 | 0.55 | 0.25 | 1 |
| `wispy_smoke` | Wispy Smoke | Thin curling threads that fold and fade | 0.55 | 1.6 | 0.6 | (0.15, 0.05, 0) | 0.9 | 0.42 | 0.55 | 2 |
| `billowing_fire` | Billowing Fire | Fat rolling billows with a hot core | 1.4 | 2.4 | 1.0 | (0, 0, 0) | 2.0 | 0.38 | 0.8 | 2 |
| `rolling_plume` | Rolling Plume | Large slow sideways lobes | 1.05 | 2.0 | 1.2 | (0.45, 0.1, 0) | 1.5 | 0.50 | 0.45 | 2 |
| `chimney_draft` | Chimney Draft | Steady rising column with light cross wind | 0.85 | 1.2 | 0.5 | (0.5, 0.35, 0) | 1.1 | 0.62 | 0.6 | 2 |
| `storm_gust` | Storm Gust | Hard side wind with sharp eddies and heavy drag | 2.6 | 2.8 | 1.4 | (2.4, 0.2, -0.6) | 3.2 | 0.30 | 1.6 | 3 |
| `vortex_twist` | Vortex Twist | Tight spin around the vertical axis | 1.8 | 3.6 | 2.0 | (0, 0.2, 0) | 2.2 | 0.34 | 1.0 | 2 |
| `ember_storm` | Ember Storm | Fast fine detail and high vorticity | 3.4 | 4.2 | 1.8 | (-0.8, 0.6, 0.9) | 4.5 | 0.24 | 2.2 | 4 |
| `dense_fog_drift` | Dense Fog Drift | Low heavy fog that creeps along the floor | 0.38 | 0.9 | 0.3 | (0.35, -0.05, 0.2) | 0.7 | 0.78 | 0.3 | 2 |

Two more fields differ per profile and are written too: `velocity_damping`
(0.35 for Dense Fog Drift down to 0 for the fire presets),
`subgrid_strength`/`subgrid_scale` (up to 0.5 at 0.9 cells for Ember Storm)
and the force box `falloff` (0.3 to 0.7).

The seed rule is fixed: `turbulence_seed = 2654435769 XOR seed_offset`, with a
different offset per profile, so the same profile always gives the same field
and two profiles never share a noise pattern.

## API

```rust
use openember_graph::turbulence::{TURBULENCE_PRESETS, apply_to_graph, by_id};

let preset = by_id("billowing_fire").expect("known preset");
let changed = apply_to_graph(&mut document.graph, preset);
```

- `by_id(id)` and `by_name(title)` look a profile up.
- `apply_to_simulation(preset, &mut SimulationParams)` writes the solver rows.
- `apply_to_force(preset, &mut ForceParams)` writes the Turbulence Force rows.
- `apply_to_graph(&mut Graph, preset)` writes the Simulation node and every
  Turbulence Force node in one call and returns true when anything matched.

The profiles are covered by `cargo test -p openember-graph --lib turbulence`
(unique ids and names, safe ranges, apply stability, force box and mask kept,
graph apply touches only Simulation and Turbulence forces).

## Falloff shapes and the noise domain guide (v0.55.4)

The Turbulence Force (and every other Force kind) adds **Falloff shape** under
Falloff in the General tab. The saved field is `falloff_shape` with values
`box` (default, old files load as box), `sphere` and `cylinder`; the CLI and
MCP reach it through `node set <project> <node> falloff_shape=sphere`
(`box`, `sphere`, `cylinder`) and generic node get/list.

- **Box** uses `size` as the full extents on all three axes.
- **Sphere** uses radius `size[0] / 2`; `size[1]` and `size[2]` do not change
  the sphere.
- **Cylinder** stands along Y: radius `size[0] / 2`, height `size[1]`.
- The shape is implemented in the shared CPU force port
  (`crates/openember-graph/src/sample/flight.rs` and `volume_forces.rs`), the
  graph compiler, the GPU force uniform (`falloff_shape` u32 in `ForceSpec`,
  `force_layout.rs` and `force.wgsl`) and the CPU fallback, so volume,
  particle and Both modes agree. The old `pad2` slot became `falloff_shape`;
  uniform size is unchanged.

The viewport draws the selected force's bounds in the accent colour: a 12-edge
box, three great rings for a sphere, or two rings and four side lines for a
cylinder. Every force also draws its direction hint (wind arrow, vortex ring
and axis). A Turbulence Force additionally draws a 3×3×3 lattice of small
crosses inside its falloff shape in the Primer notice colour, so the noise
domain is visible while strength, frequency, time scale and size are tuned.
The guide follows the chosen shape: a sphere drops the lattice corners outside
its radius and a cylinder keeps the radial columns inside its radius and
height.

Screenshot: `ui_primer_force_falloff_shape_{dark,light}_1440x900.png` shows the
Turbulence Force node with Falloff shape Cylinder, its bounds and the guide.
