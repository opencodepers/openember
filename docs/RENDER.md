# Render settings, lighting, scattering, emission ramps and AOVs

Version 0.46.0 closes the render parity item against EmberGen. Every control is
stored on the Render node in the `.ember` project, so the Render tab in Node
Details, the floating **Edit → Render settings…** window, the live viewport
preview, the export queue and render, `openember-cli` and the built-in MCP
server all read and write the same numbers. Old projects load with the defaults
below, which keep the previous frame.

## Render settings

The **Render** tab of the Render node starts with a **Render settings** group.
The floating Render Settings window shows the same rows.

| Field | CLI / MCP key | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| Resolution | `render_resolution` | `256` | 16..1024 | Cells along one axis for a headless render |
| Samples | `render_samples` | `8` | 1..1024 | Accumulated samples per still or exported frame |
| Quality tier | `render_quality` | `high` | `draft`, `balanced`, `high` | `draft` selects the fast look quality; the others select the full look |
| Exposure | `exposure` | `0.0` | -20..20 stops | Linear gain before the tone curve |
| Gamma | `gamma` | `2.2` | 0.1..8 | Display gamma after the tone curve |
| Tone map | `tonemap` | `aces` | `linear`, `reinhard`, `aces`, `filmic` | Display curve |

`render_resolution`, `render_samples` and `render_quality` are saved settings:
the CLI render uses `render_resolution` as its grid when no `--res` is given,
uses `render_samples` when no `--samples` is given, and maps `render_quality`
to the look quality tier. The live viewport keeps its interactive resolution
tier and maps the quality tier onto the look, so a **draft** preview is fast and
exports at the saved size and sample count.

## Lighting

| Field | CLI / MCP key | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| Key azimuth | `light_azimuth` | `-38` | -180..180 deg | Key light angle around the up axis |
| Key elevation | `light_elevation` | `46` | -90..90 deg | Key light angle above the ground |
| Key direction | `key_direction` | `0,0,0` | XYZ | Explicit travel direction; all zero uses azimuth and elevation |
| Key colour | `key_color` | `0,0,0` | RGB 0..1 | Explicit key colour; all zero uses `key_temperature` |
| Key temperature | `key_temperature` | warm studio key | K | Blackbody key colour when `key_color` is zero |
| Ambient | `ambient_light` | `0.04` | 0..4 | Strength of the fill light from every side |
| Ambient colour | `ambient_color` | `0,0,0` | RGB 0..1 | Explicit ambient colour; all zero uses the cool 8000 K fill |
| Shadows | `shadows` | `true` | bool | Enables the long key-light shadow march and floor shadows |
| Shadow strength | `shadow_strength` | `1.0` | 0..1 | How dark the shadow side goes, 1 keeps the full shadow |
| Shadow softness | `shadow_softness` | `0.0` | 0..1 | Broadens the shadow terminator and penumbra at each sample |
| Shadow steps | `shadow_steps` | `40` | 2..256, 0 auto | Steps of the long light march |
| Self-shadow | `self_shadow` | `true` | bool | Smoke shadows the smoke inside the volume |
| Self-shadow strength | `self_shadow_strength` | `1.0` | 0..1 | How dark the self shadow goes |
| Self-shadow steps | `self_shadow_steps` | `8` | 0..64 | Cheap density self-shadow steps, 0 turns it off |
| Self-shadow distance | `self_shadow_distance` | `0.65` | 0.05..4 | How far toward the light the density self-shadow march reaches, as a fraction of the box diagonal |
| Shadow density | `volume_light.shadow_density`, `shadow_density` | `1.0` | 0..4 | How strongly smoke between a Volumetric Light and a sample blocks it |

Shadows are real light transport, not a flag. `shadows` and `shadow_strength`
darken the key light measure in the raymarch and the floor; `self_shadow` and
`self_shadow_strength` darken dense interior samples, so a plume keeps a bright
rim and a dark core; `shadow_softness` spreads the light march offset and
widens the penumbra; `self_shadow_distance` limits or extends the reach of the
density march. All four change rendered pixel values and are covered by device
tests.

## Scattering

| Field | CLI / MCP key | Default | Range | Meaning |
| --- | --- | --- | --- | --- |
| Scattering | `scattering` | `true` | bool | Enables the scattered light term |
| Amount | `scatter_amount` | `1.0` | 0..4 | Multiplier on the scattered light |
| Colour | `scatter_color` | `1,1,1` | RGB 0..1 | Tint on the scattered light |
| Albedo | `scatter_albedo` | `0.88,0.92,0.96` | RGB 0..1 | Single-scatter albedo of the smoke per channel |
| Anisotropy | `scatter_anisotropy` | `0.0` | -0.95..0.95 | Henyey-Greenstein forward (positive) or backward (negative) phase; zero keeps the symmetric phase |
| Multiple scattering | `multiple_scattering` | `0.45` | 0..1 | Fill added in blocked samples without lifting the lit face |

The scattered light is driven by the existing density and temperature fields
and the key, ambient and volume lights. Soot near the flame darkens the albedo
through temperature and density; the cool plume keeps the clean `scatter_albedo`
tint.

## Emission intensity ramps

**Emission ramps** are edited as a stop list with add, move and delete. Every
stop stores `[r, g, b, position, value]`: the colour, its position along the
axis from 0 to 1, and an emission intensity value from 0 to 16. Click the Add
stop button (Octicon `plus`) to add a stop at the midpoint of the last gap,
drag a stop handle to move it, edit its colour swatch, position and value, and
press the Delete stop button (Octicon `trash`) to remove the selected stop. An
empty ramp falls back to the fixed four-stop `emission_ramp`, so old files draw
the same fire.

| Field | CLI / MCP key | Default | Meaning |
| --- | --- | --- | --- |
| Ramp on | `emission_ramp_on` | `false` | Enables the emission ramp |
| Legacy source | `emission_source` | `temperature` | `temperature` or `density` for the fixed ramp |
| Fixed ramp | `emission_ramp` | four stops | `r,g,b,pos;…` fixed stops |
| Temperature ramp | `emission_temperature_ramp` | empty | `r,g,b,pos,value;…` stops over `temperature / 4`, up to 8 stops |
| Density ramp | `emission_density_ramp` | empty | `r,g,b,pos,value;…` stops over `density`, up to 8 stops |
| Density ramp on | `density_ramp_on` | `false` | Colours smoke with the density ramp |
| Density ramp | `density_ramp` | four stops | Fixed smoke colour ramp |

The temperature ramp replaces the legacy colour when non-empty. The density
ramp multiplies that colour per channel by its sampled `[r, g, b] × value`, so
its value acts as an intensity envelope over density. Both ramps are applied
in the raymarcher and in the CPU look helper, and are covered by tests.

## Colour mapping and live preview

`exposure`, `gamma` and `tonemap` grade the linear image before the display.
Tone map choices are **Linear** (clamped), **ACES** (fitted, default),
**Reinhard** (`c / (1 + c)`, normalised so 1 maps to 1) and **Filmic**. `bloom`
settings stay on the same look. Every control writes the look block that the
viewport uses, so dragging exposure, gamma, tone map, lighting, scattering or a
ramp stop updates the **Render** viewport tab live. The exported frame and
still use the same mapping.

## AOV outputs and EXR layers

The render AOV set has ten entries. Each entry is its own pass in the renderer
and its own selectable output in the export panel, CLI and MCP. In a
multi-layer EXR each layer is named `<layer>.R`, `<layer>.G`, `<layer>.B`,
`<layer>.A`.

| AOV | Name (`--aov`, manifest) | EXR layer | Channels / content |
| --- | --- | --- | --- |
| Beauty | `beauty` | `beauty` | R, G, B graded beauty, A coverage |
| Emission | `emission` | `emission` | R, G, B emitted light, A coverage |
| Density | `density` | `density` | Density copied to R, G, B |
| Temperature | `temperature` | `temperature` | Temperature copied to R, G, B |
| Velocity | `velocity` | `velocity` | Flow velocity X/Y/Z in R/G/B |
| Motion Vector | `motion-vector` | `motion_vector` | Screen motion X/Y biased to mid grey in R/G, depth in B |
| Depth | `depth` | `depth` | Distance to the first dense sample in R, near is dark |
| Normal | `normal` | `normal` | Density gradient normal X/Y/Z mapped 0..1 to R/G/B |
| Shadow | `shadow` | `shadow` | Shadow transmittance in R, white is lit and black is shadowed |
| Scattering | `scattering` | `scattering` | Scattered light with no emission in R/G/B |

The legacy `fuel`, `pressure` and `six-point` AOVs remain available for old
projects and `--aov all`.

In the app, tick AOVs in the export panel; **EXR passes → One file, all passes**
writes every ticked AOV (or the ten core AOVs when none is ticked) as layers in
one EXR. `render --format exr-layers` does the same in the CLI and MCP; with no
`--aov` it writes the ten core layers, and `--aov motion-vector --aov shadow`
selects a subset. PNG AOV export still writes one PNG sequence per selected AOV
beside the beauty pass.

## UI

- **Node Details → Render tab**: Render settings, Lighting, Scattering, Colour
  mapping and Emission ramps groups at the top of tab 0, followed by the
  existing Output and Look controls. Every row uses Primer tokens, Octicon SVG
  icons and no typed glyphs.
- **Edit → Render settings…**: the floating Primer window (light and dark) has
  the same render, lighting, scattering, colour mapping and ramp controls and
  writes the same document fields with one undo step per edit.
- **Render viewport tab**: live preview of every change. The pass dropdown can
  show the ten AOV passes as well as the existing passes.

## `.ember` round trip and migration

Every field above is a serde-defaulted field on `RenderParams`. New fields are
serialized on save and parsed on load. Old `.ember` files without the new keys
load with the defaults in the tables: resolution 256, samples 8, quality high,
self-shadow distance 0.65, shadow softness 0, scatter albedo
`0.88,0.92,0.96`, multiple scattering 0.45, empty variable ramps, automatic key
and ambient colours. `PROJECT_VERSION` is unchanged because the change is
additive. Each Render node holds its own copy, so two Render nodes in one graph
keep independent settings.

## CLI and MCP

`render settings` reads or sets fields through the shared command table used by
both the CLI and MCP:

```
openember-cli render settings project.ember --json
openember-cli render settings project.ember \
  render_resolution=512 render_samples=32 render_quality=high \
  exposure=1.2 gamma=2.2 tonemap=reinhard \
  light_azimuth=20 light_elevation=50 ambient_light=0.1 \
  self_shadow=true self_shadow_strength=0.9 self_shadow_distance=1.2 \
  shadow_softness=0.6 \
  scatter_albedo=0.8,0.7,0.6 multiple_scattering=0.7 \
  emission_ramp_on=true \
  emission_temperature_ramp=1,0.2,0.05,0,0.25\;0.9,0.95,1,1,1.5 \
  emission_density_ramp=1,1,1,0,0.5\;1,1,1,1,1 --json
openember-cli render scene.ember --format exr-layers --aov motion-vector --aov shadow
```

Values clamp like the UI: resolution 16..1024, samples 1..1024, self-shadow
distance 0.05..4, shadow softness 0..1, multiple scattering 0..1, and ramps
keep at most 8 stops. Invalid fields, ramp rows and quality names return a
usage error. `--out <path>` writes a copy. MCP exposes the same command through
`render_settings` and forwards the same arguments and JSON result.

## Golden hashes

The frozen 488-float look block and its hashes are unchanged:
`0x48a7b2e9b41e16c4` (prefix) and `0xef27bc9c0005b1fe` (full default).
v0.46.0 appends the self-shadow distance, the two variable emission ramps and
their counts, giving a 620-float `pack_v046()` block. New FNV-1a 64 golden
hashes over `pack_v046()`:

- default: `0xb61cda7a6184dd01`
- shadows off, soft 0.75, self-shadow reach 1.25: `0x66bca2d54b5d86be`
- Reinhard, exposure 2.5, gamma 1.8 and variable emission ramps:
  `0xa6863c7340fa6bb7`

## Tests

- `crates/openember-render/tests/render_settings.rs`: v0.46.0 defaults, clamps,
  pack lanes, variable ramp interpolation, the frozen block and the three new
  golden hashes.
- `crates/openember-render/tests/render_settings_gpu.rs`: shadow softness and
  self-shadow distance change pixels and darken correctly, scatter albedo and
  both variable ramps change pixels, all five new AOV passes render distinct
  non-empty frames, and Reinhard differs from Linear and ACES.
- `crates/openember-io/tests/export_exr_layers.rs`: the ten core AOV layers
  exist by name with non-empty data and named `R/G/B/A` channels.
- `crates/openember-graph/tests/render_pass.rs`: old `.ember` migration to the
  defaults, every new field round-trips through JSON, and two Render nodes keep
  independent settings.
- `crates/openember-cli/tests/render_settings.rs`: every new field round-trips
  through the CLI and clamps or rejects bad input.
- Full suite with `OPENEMBER_GPU_TESTS=1` on software Vulkan, `cargo fmt --all
  -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## 0.53.0 render quality

See [RENDER-QUALITY.md](RENDER-QUALITY.md) for the physical fire model, the render scene, new settings and proof images.


## 0.54.0 adaptive primary step and three-tone fire

With the physical fire model on, each primary raymarch step reads one probe
density ahead along the ray and sets the next step from the slope: empty space
steps 4x the base step (maximum), steep sheets step 0.30x, smooth dense gas up
to 1.5x, and the loop budget is 3x the base sample count. The blackbody range
now covers temperature 0..4 (900 K..3800 K in the scene presets), brightness is
normalised at `temperature_max_k`, soot is a 0..1 term that peaks where burnt
gas cools, and the blue band is width 0.6 around `blue_temperature`.
