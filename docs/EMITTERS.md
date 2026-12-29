# Emitter density and temperature curves (v0.53.0)

Every Emitter has two multi-point curves over its normalized life:
`density_curve` and `temperature_curve`. Each curve has `enabled` and a list of
points `{ age, value }` with age 0 to 1 and a non-negative multiplier value.
Sampling is linear between points and clamped at the first and last point; an
empty or disabled curve is a constant multiplier of 1.0, so old files keep
constant emission.

- **Solver:** each step samples both curves at `normalized_age(time, start_time,
  duration, span)` and applies the density multiplier to injected density and
  fuel, and the temperature multiplier to injected temperature. Particle puffs
  use the same multipliers in `emitter_fields`.
- **UI:** Node Info → Emitter → **Emission** shows a ramp preview for each curve
  with an enable box and an **Edit** Octicon button that opens the Primer
  **Curve editor** on the **Emitter curves** tab. The editor draws both curves
  over age 0 to 1 and multiplier 0 to 2, with draggable points, double-click to
  add a point on the graph, right-click a point to delete it, **Add point**,
  **Reset to 1**, point value labels and the same light and dark Primer tokens
  and Octicon SVGs as the rest of the window.
- **Files:** both curves save in `.ember` and scene JSON; a project without
  them loads with disabled curves and constant 1.0.

Tests: `crates/openember-graph/tests/v053.rs` covers sampling, clamping,
disabled curves, normalized age, project round trip and solver field injection;
app tests cover the Emission tab drawing both curve rows and the curve editor
with multi-point curves.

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

## Curve editor tools and presets (v0.54.0)

The Primer **Curve editor → Emitter curves** tab now edits curves across
emitters as well as points:

- **Clipboard:** the top bar has **Copy both curves** and **Paste both curves**;
  each curve row has its own **Copy** and **Paste** buttons. The clipboard is
  kept in the app for the session and stores the exact `EmissionCurve` points
  and enabled state. Pasting writes an independent copy to the target curve
  (and enables it), so a curve can be copied from one emitter to another or
  swapped between density and temperature without touching the source.
- **Mirror and Reverse:** each row has **Mirror** (value becomes
  `max(0, 2 − value)`, flipping around the 1.0 multiplier line and never going
  negative) and **Reverse** (age becomes `1 − age`, reversing the curve over
  the emitter's life). Both change only that row's curve.
- **Presets row:** **Linear** (0 → 1), **Ease in** (t²), **Ease out**
  (1 − (1 − t)²) and **Pulse** (0 → 1 → 0 at ages 0, 0.25, 0.5, 0.75 and 1).
  A preset replaces that row's curve and enables it. Preset curves are
  sampled with the same linear interpolation and clamped ends as hand-edited
  curves, so the solver and particle puffs see the same result.

The CLI and MCP share the new `curves` command:

```sh
openember curves project.ember Emitter --density-preset pulse \
  --temperature-preset linear --mirror-temperature --json
openember curves project.ember "Emitter B" --copy-density-from Emitter \
  --reverse-density --out copy.ember --json
```

Flags: `--density-preset <linear|ease-in|ease-out|pulse>`,
`--temperature-preset <...>`, `--mirror-density`, `--reverse-density`,
`--mirror-temperature`, `--reverse-temperature`,
`--copy-density-from <emitter>`, `--copy-temperature-from <emitter>`, `--out`
and `--json`. Operations apply in a fixed order: copy, preset, mirror, reverse,
so `--copy ... --reverse` copies first and then reverses. The JSON result
prints both curves with their points and whether the project was saved; an
unknown preset exits 1 with error code `usage`.
