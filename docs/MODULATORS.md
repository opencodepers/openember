# Oscillators, modulators and parameter overrides

Version 0.40.0 lets a graph drive any animatable numeric node parameter with an
**Oscillator** or a **Modulator**, and shows each Node Details row's override
state: **none**, **timeline**, **pinned** or **modulated**.

## Oscillator node

An Oscillator node produces one number at every solve step from its waveform
and time. The parameters are:

| Field | Meaning |
| --- | --- |
| `shape` | `sine`, `triangle`, `saw`, `square`, `noise` or `constant` |
| `rate` | cycles per second (Hz) |
| `amplitude` | swing above and below `offset` |
| `offset` | middle value |
| `phase` | phase shift in cycles |
| `target` | optional generic target: a node id and a parameter path |

`value(seconds)` is `offset + wave(shape, seconds * rate + phase) * amplitude`.
`noise` is a deterministic hash of the whole cycle number, so the same frame
always gives the same value and two runs agree. `constant` is `1.0`, which with
`amplitude` and `offset` gives a fixed value.

The Output tab of the Oscillator node picks the target as a **Node** and a
**Parameter** from the graph. A target can be any numeric field of any other
node; it is not a fixed list. If no generic target is set, an Oscillator
connected to a node's Modulator input keeps its legacy compiled write path.

## Generic parameter addressing

`crates/openember-graph/src/params/param.rs` addresses a numeric parameter by a
JSON field path over the serialized `NodeKind`:

- `strength`, `fuel`, `temperature`, `rate`, `value` name a scalar field;
- `gravity.0`, `size.1`, `velocity.2` name one component of a vector or array;
- paths nest through structs and enums, for example `shape.position.0`.

`numeric_paths(kind)` lists every numeric path of a node, `read_param` reads one
and `write_param` writes one. A path that does not exist or is not a number is
ignored, so a stale target in an old file cannot break a solve.

## Modulator node

A Modulator node reads an animatable numeric parameter from another node as its
input and remaps it onto a target parameter:

| Field | Meaning |
| --- | --- |
| `source` | input parameter: a node id and a parameter path |
| `target_param` | output parameter: a node id and a parameter path |
| `input_min`, `input_max` | input range mapped to 0..1 |
| `output_min`, `output_max` | output range mapped from 0..1 |
| `response` | response curve exponent: 1 is linear, <1 pushes early, >1 pushes late |
| `range_min`, `range_max` | final clamp on the written value |
| `kind`, `shape`, `rate`, `phase`, `value`, `amount` | the legacy modulator source for kinds that do not pick a `source` |

The remap is:

1. `t = (raw - input_min) / (input_max - input_min)` (clamped to 0..1);
2. `t = t.clamp(0, 1).powf(response.max(1e-3))`;
3. `out = output_min + t * (output_max - output_min)`;
4. `out.clamp(range_min, range_max)`.

With a `source` chosen, the raw input is read from that parameter at the current
step, so a change written by an oscillator or another modulator is seen in the
same step. Without a `source`, the modulator uses its own waveform or constant
value as before.

The Modulator panel shows the source parameter, input range, response, output
range and clamp on its tabs. The node card summary names the source node and
path when one is chosen.

## While the graph solves

`generic_writes(graph, frame, fps)` collects every Oscillator generic target and
every Modulator `target_param` write. `apply_modulation(graph, frame, fps)`
writes those absolute values onto the graph. The app's `step_once` checks
`has_generic_modulation(&graph)`:

- when false, it runs the exact v0.39.0 solver path (no clone, no recompile);
- when true, it clones the graph, calls `apply_modulation`, compiles the copy
  with `openember_graph::compile`, and steps the solver with the compiled
  parameters, emitters and forces for that frame.

Legacy modulator `WritePath` targets still go through the compiled scene and
`modulate::apply`. Because generic writes are absolute for a frame, applying the
same frame twice gives the same result, and two runs are deterministic.

## Node Details override states

Every numeric row in Node Details resolves to one of four states:

| State | Badge Octicon | Meaning |
| --- | --- | --- |
| none | `circle` | no override; the node's own value is used |
| timeline | `diamond` | the row has timeline keys and follows them |
| pinned | `pin` | a fixed value wins over keys and modulation |
| modulated | `graph` | an oscillator or modulator writes this row |

Right-click a row's badge or value menu to set any state. Pinned values are kept
per row in the tracker and survive playback; a pinned row stays editable and
keeps its value instead of the keyed or modulated one. The row menu's **Reset**
returns the row to none in one click and drops its pinned value. Rows that have
no explicit state show **timeline** when they have keys and **modulated** when a
generic or legacy modulator writes them.

The badges are real Octicons from the bundled icon set, drawn through the Primer
theme (light and dark tokens); there are no typed glyphs or emoji. A pinned row
shows its value in the row's number field; clearing the pin restores the
timeline or modulated value.

## Hotkey

**Ctrl+Shift+K** (`Command::PinParameter`, id `pin_parameter`) toggles the last
clicked Node Details row between **pinned** and **none**. It is listed in
`docs/HOTKEYS.md`, the keybinding editor and the hotkey help dialog. It was not
bound in v0.39.0 or earlier.

## Scene JSON and compatibility

The scene document (format version 3, project format version 5) stores:

- Oscillator nodes with optional `target: { node, param }`;
- Modulator nodes with `source`, `target_param`, `input_min`, `input_max`,
  `output_min`, `output_max` and `response`;
- `overrides` as a map from row label to `none`, `timeline`, `pinned` or
  `modulated`, and `pinned_values` as a map from row label to a number.

Both maps are omitted when empty and every new field has `serde(default)`, so
older scene `.json` files and `.ember` presets without them load with no target,
no source and no overrides. Round-trip tests cover the full document, including
links between oscillator/modulator nodes, overrides and pinned values, and old
oscillator/modulator JSON without the new fields.

## Determinism

The golden look hash `0x48a7b2e9b41e16c4` and the full look hash
`0xef27bc9c0005b1fe` are unchanged. A scene with no generic modulator or
oscillator target takes the unchanged v0.39.0 path and produces byte-identical
output.

## Performance

Measured on the cloud VM host `uw5bp8rgty`, AMD Ryzen 7 3800X 8-Core Processor
(4 vCPU), 15 GiB RAM, Ubuntu 24.04, **no hardware GPU**, CPU release build,
4 worker threads, one fixed substep, 30 warm-up steps and 120 captured frames
(90 steady frames after the 30-frame skip). Each pair ran interleaved ABBA for
four runs per mode. **Modulators off** is the plain `openember profile`;
**on** adds `--modulators`: the oscillator and modulator graph is evaluated
and recompiled every frame before the same CPU solve. The table is the median
of the four run medians (the four runs in brackets).

| Grid | Modulators | Median of run medians ms | Runs ms |
| --- | --- | ---: | --- |
| 64³ | off | 12.551 | 12.913 / 12.673 / 12.374 / 12.429 |
| 64³ | on | 12.623 | 12.707 / 15.946 / 12.540 / 12.347 |
| 128³ | off | 94.418 | 88.137 / 97.096 / 91.740 / 100.693 |
| 128³ | on | 94.848 | 93.315 / 97.045 / 92.012 / 96.382 |

The difference of the medians is +0.072 ms at 64³ and +0.430 ms at 128³
(0.6% and 0.5% of the total), inside the shared VM's run-to-run spread: one
64³ on run was 15.946 ms and the 128³ block ranged from 88.1 to 100.7 ms.
No speedup is claimed. The modulation work itself (apply the generic writes
and recompile the graph) is small beside the volume solve. These are CPU
software timings only. No hardware-GPU number is claimed.
