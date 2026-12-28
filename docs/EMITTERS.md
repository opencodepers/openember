# Emitter blending weights

Several Emitter and Particle Emitter nodes can feed one Simulation. Each node
has a **Blend weight** from 0 to 1, and the sources mix in proportion to their
weights at every cell they both cover.

## What the weight does

For one cell, every active emitter that covers it contributes

```
weight_i * shape coverage_i * (fuel or temperature)
```

and the result is divided by the sum of `weight_i * shape coverage_i`. The mix
is therefore relative:

- Two overlapping emitters with weights 0.75 and 0.25 give a 75/25 mix of
  their density and temperature, whatever their absolute fuels are.
- Equal weights (the default, 1.0 each) give the plain average, which is what
  older projects without a `weight` field do.
- A weight of 0 removes the emitter from the mix entirely; it injects nothing.
- A single emitter keeps its own value at any weight above 0: the weight is a
  mix ratio, not a volume knob. Use Fuel, Temperature or Rate for strength.
- Velocity targets mix the same way, and particle puffs scale their fuel and
  heat by the weight.

Weights are clamped to 0..=1 in the solver. The field is stored on the
`emitter` and `particle_emitter` nodes of an `.ember` project as `weight`; a
project written before this field loads with weight 1.0.

## In the app

Select an Emitter node and open the **Emission** tab of Node Info. **Blend
weight** sits under Temperature with a 0 to 1 drag value. On a Particle
Emitter it is the last row of the **Injection** tab. Both rows are keyable on
the timeline with the diamond: path `emitter.weight` for an Emitter and
`particle.weight` for a Particle Emitter. The key writes the compiled emitter
at every frame, so a weight can fade one source out and another in.

## In the CLI and MCP

The `emitters` command lists the emitters of an `.ember` project and edits
their weights:

```sh
openember-cli emitters project.ember
openember-cli emitters project.ember Flame=0.25 Embers=0.75 --json
openember-cli emitters project.ember 3=0.5 --out copy.ember --json
```

- **Arguments:** `<project>` and zero or more `name_or_id=weight` assignments.
  A name is the node name; an id is the node id with or without `#`.
- **Flags:** `--out <path>` saves to a copy instead of editing in place;
  `--json` prints `emitters` (id, name, type, weight, fuel, temperature),
  `changed` and `saved`.
- Weights must be numbers from 0 to 1. An unknown or ambiguous name fails with
  code `emitter`; a bad weight or a malformed assignment fails with code
  `usage`.

The MCP server exposes the same command as the `emitters` tool because its
tools are generated from `openember_core::COMMANDS`. `render`, `render still`,
`export vdb`, `export flipbook` and `blender` all load `.ember` projects
through the same compiler, so the saved weights apply to every render path.


## The Ring shape (0.54.0)

`ring` is a first-class primitive: a thin flat annulus in the xz plane, like a
ring of logs. Fields (all saved in `.ember`):

| Field | Meaning | Default |
| --- | --- | --- |
| `ring_inner` | inside radius, m | 0.30 |
| `ring_width` | radial band thickness, m | 0.08 |
| `ring_thickness` | vertical thickness, m | 0.05 |
| `ring_noise` | strength of the tearing noise, 0 off to 1 full | 0.0 |
| `ring_noise_scale` | grid cells per noise feature (largest octave) | 6.0 |
| `ring_noise_octaves` | noise octaves, 1 to 4 | 3 |
| `ring_noise_seed` | noise seed | 1 |

The noise sums `ring_noise_octaves` value-noise octaves of the seeded `hash3`
lattice at `local / (cell * ring_noise_scale)` (each octave twice the frequency
and half the amplitude), drifting up y at `0.9 / (cell * ring_noise_scale)`
per second. It changes three things per cell: the fuel rate (noise below 0.30
is a gap, above 0.78 a full tongue, scaled by `ring_noise`), the injection
speed (0.25x to 1.7x at full strength) and a lateral lean in x and z of up to
0.55 of the emitter's velocity rate. Off a ring, or with `ring_noise` 0, the
values are neutral and older shapes are unchanged.

In the app: Shape panel, Kind = Ring, rows Inner radius, Band width,
Thickness, Noise, Noise cells, Noise octaves, Noise seed.

In the CLI and MCP the generic `node set` command writes any field:

```
openember-cli node set campfire.ember "Shape" kind=ring ring_inner=0.34 ring_width=0.07 ring_thickness=0.045 ring_noise=0.85 ring_noise_scale=8 ring_noise_octaves=3 ring_noise_seed=17
```

MCP: the `node` tool with the same arguments. The web Shape panel has the same
Ring rows. Presets that use the ring: Campfire Ring (`campfire_ring`), Scene
Campfire (`scene_campfire`), Candle (disc ring plus wick column) and Scene
Plume (`scene_plume`).
