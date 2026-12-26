# Render quality: volumetric light, self-shadow, motion blur, bloom and tone mapping

Version 0.37.0 adds the render-quality controls. Every control lives on the
project document (the Render node and the Volumetric Light node), so the live
viewport, the render queue, `render animation`, the headless CLI and the built-in
MCP server all read the same numbers. One saved project gives the same frame in
every path.

## Volumetric Light node

The node library and the Add menu list **Volumetric Light** (kind
`volume_light`, pins Scene → Scene). Wire it into the Render node's Scene
input. Up to four wired, enabled lights are packed into the look; a fifth is
ignored. The render settings panel can also add one and wire it for you.

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `enabled` | bool | `true` | Light is packed and shaded |
| `kind` | `point` or `directional` | `point` | Position light with 1/r falloff, or a parallel light with a cone angle |
| `color` | RGB 0..1 | `1.0, 0.72, 0.42` | Light colour |
| `intensity` | number | `2.5` | Brightness in the smoke |
| `position` | x,y,z | `0, 0.1, 0` | Point light position in scene units |
| `direction` | x,y,z | `0.35, -1, 0.2` | Directional light travel direction |
| `falloff` | number | `2.0` | Distance falloff exponent for a point light |
| `angle` | degrees | `0` | Half angle of a directional light's soft cone; `0` is no cone |
| `shadow_density` | number | `1.0` | How strongly smoke between the light and a point blocks it |

A volume light adds in-scattered light along the camera ray: the marcher
samples the density toward the light and multiplies the scattering by the
optical depth of the smoke in between. Thick smoke therefore casts visible
shafts and shadows through the plume. The march uses the same cheap
`self_shadow_steps` count as the density self-shadow.

## Density self-shadow

`shadow_steps` (long light march, default 8) and `self_shadow_steps` (cheap
density self-shadow march, default 8) are on the Render node, together with the
`self_shadow` switch and `self_shadow_strength` amount.

The self-shadow step marches from each sample toward the light through the
smoke's own density with a density-weighted optical depth. Thick interior
samples darken more than thin edges, so a dense plume reads as a volume with a
bright rim and a dark core instead of a flat cut-out. The step count trades
quality for speed: 4 is coarse, 8 is the default, 16–24 is smoother.

## Motion blur

`motion_blur` (0..1+ mix, default 0.0), `motion_shutter` (shutter angle in
degrees, default 180 = half-frame exposure) and `motion_samples` (taps per
pixel, default 4) are on the Render node.

The viewport and the animated queue/exporter sample the look from the same
`LookSettings`; the raymarcher spreads the flow velocity by
`flow × motion_blur × 0.02 × (shutter / 180)` and takes `motion_samples`
evenly spaced taps over the open interval around the sample. There is no
random term: a second run of the same animation at the same settings writes
byte-identical PNGs, motion blur included.

Set `motion_samples` to 1 to turn the blur off without changing the mix, or
`motion_blur=0` to keep the same samples with no spread.

## Bloom and tone mapping

`tonemap` selects the display curve: `linear` (clamped linear), `filmic` (soft
filmic shoulder) or `aces` (ACES-style, default). `exposure` and `gamma` scale
the linear image before the curve. `bloom_strength`, `bloom_threshold` and
`bloom_radius` set the bloom added before tone mapping. The same look block is
used by the viewport and the exporter, so a change in the panel changes both.

## Render Settings panel

**Edit → Render settings…** opens one floating Primer window, light and dark,
with Octicon section icons only. It edits the Render node's tone mapping,
exposure, gamma, bloom, shadows, self-shadow, step counts and motion blur, and
the first Volumetric Light node's fields. **Add volumetric light** creates a
Volumetric Light node and wires it to the Render node. Every edit goes through
the document's normal undo snapshot: Ctrl+Z / Ctrl+Y undo and redo the whole
edit, and a slider drag is one step.

## CLI and MCP

`render settings` is an entry in the shared command table, so the CLI and the
built-in MCP server expose the same name and arguments. Existing commands are
unchanged.

```
openember-cli render settings project.ember --json
openember-cli render settings project.ember \
  tonemap=filmic exposure=1.4 bloom_strength=0.35 bloom_threshold=1.1 \
  self_shadow=true self_shadow_steps=12 \
  motion_blur=1.0 motion_shutter=180 motion_samples=4 \
  volume_light.kind=point volume_light.intensity=8 \
  volume_light.falloff=2.6 volume_light.shadow_density=1.6 --json
```

The first `volume_light.*` assignment on a project with no Volumetric Light
node adds one and wires it into the Render node. `--out <path>` saves to a
copy instead of editing in place.

Render fields: `exposure`, `gamma`, `tonemap`, `bloom_strength`,
`bloom_threshold`, `bloom_radius`, `shadows`, `shadow_strength`, `self_shadow`,
`self_shadow_strength`, `shadow_steps`, `self_shadow_steps`, `scattering`,
`scatter_amount`, `motion_blur`, `motion_shutter`, `motion_samples`.

Volume light fields: `volume_light.enabled`, `volume_light.kind`,
`volume_light.color`, `volume_light.intensity`, `volume_light.position`,
`volume_light.direction`, `volume_light.falloff`, `volume_light.angle`,
`volume_light.shadow_density`.

`--json` returns `project`, `render`, `volume_light` (or `null`) and `set`, the
list of fields written. `render animation` and `render` use the document
fields as saved: no extra flag is needed.

## Look hash

The golden look hash `0x48a7b2e9b41e16c4` (the frozen 372-float block and the
old 420-float block) is unchanged. The full 488-float look hash moved
deliberately from `0x61cbcf2222d9989c` to `0xef27bc9c0005b1fe` because the
0.37.0 fields are appended after the frozen 420 floats. A project saved before
0.37.0 packs the defaults for the new floats and still draws the old frame.

## Tests

- `crates/openember-render/tests/render_settings.rs`: look pack length and
  hashes.
- `crates/openember-app/src/render_settings_panel.rs`: panel edits undo and
  redo, and a volumetric light round-trips through project JSON.
- `crates/openember-app/src/look_map.rs` and `scene_map.rs`: new fields and the
  Volumetric Light node reach the look block.
- `crates/openember-app/src/export_source_tests.rs`:
  `animated_frames_are_byte_identical_on_a_second_run` runs with motion blur
  and self-shadow on and compares every PNG byte for byte.
- `crates/openember-cli/tests/render_settings.rs`: read, write and reload every
  new field with `--json`, auto-creation of the Volumetric Light node, and
  refusal of bad values.
