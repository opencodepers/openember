# Rendering

OpenEmber renders the same simulation through the viewport and the exporter.
This page covers the Render view passes, the AOV export, every render setting
with its default and range, and the CLI and MCP use. Version 0.46.0.

## Render view passes

The **Render** tab of the viewport shows one row for each pass of the scene.
Each row has a small dropdown with the four EmberGen choices, in this order:

| Dropdown | What the pass shows | Channels / file tag |
| --- | --- | --- |
| Combined | The graded look: smoke, fire, lights and background. Keeps the pass the row names when the row has no kind of its own. | `r,g,b,a` / `combined` |
| Motion Vector | The flow velocity of the fields. | `vx,vy,vz` / `motion_vector` |
| Six Point | The volume lit from six sides, top/bottom, left/right, back/front. | `r,g,b` / `six_point` |
| Data | The raw fields, density and temperature, with no lighting. | `density,temperature` / `data` |

Clicking a row name shows that pass in the viewport. Changing a dropdown
stores the choice in the view settings and immediately shows the matching real
renderer pass, so the viewport image and the dropdown never disagree. Each
choice is a full render of the same solver field, never a placeholder. The
dropdowns appear only in the Render tab; the other viewport tabs are untouched.

The choice is saved twice: in the project file under `render.pass_kinds` (one
entry per pass) and in the application settings file under `view.pass_kinds`
(one slot per pass, `255` means "no choice yet"). Save, load and reopen restore
every dropdown exactly.

## AOV export

Every AOV is its own 8-bit PNG sequence written beside the beauty pass, in the
same run folder. File names are stable: the AOV name is appended to the beauty
file stem with an underscore. With the default pattern
`{name}_{frame:04}.{ext}` and scene name `plume`, the beauty file
`plume_0000.png` has these AOV neighbours:

| `--aov` name | EXR layer | Image | Contents |
| --- | --- | --- | --- |
| `beauty` | `beauty` | PNG / EXR layer | Graded beauty image. |
| `emission` | `emission` | PNG / EXR layer | Emitted light only. |
| `density` | `density` | PNG / EXR layer | Density field, one channel copied to RGB. |
| `temperature` | `temperature` | PNG / EXR layer | Temperature field, one channel copied to RGB. |
| `velocity` | `velocity` | PNG / EXR layer | Flow velocity as RGB: red is X, green is Y, blue is Z. |
| `motion-vector` | `motion_vector` | PNG / EXR layer | Screen motion X/Y biased to grey in R/G, depth in B. |
| `depth` | `depth` | PNG / EXR layer | Distance to the first dense sample in R, near is dark. |
| `normal` | `normal` | PNG / EXR layer | Density gradient normal X/Y/Z mapped 0..1 to R/G/B. |
| `shadow` | `shadow` | PNG / EXR layer | Shadow transmittance in R, white is lit and black is shadowed. |
| `scattering` | `scattering` | PNG / EXR layer | Scattered light with no emission in R/G/B. |
| `fuel` | `fuel` | PNG | Fuel field, one channel copied to RGB (legacy). |
| `pressure` | `pressure` | PNG | Pressure field of the projection solve, one channel copied to RGB (legacy). |
| `six-point` | `six_point` | PNG | Six-point lighting terms as RGB: red is top minus half bottom, green is left minus half right, blue is back minus half front (legacy). |

The first ten entries are the v0.46.0 render AOV set. Every one is selectable in
the export panel and is written as its own named layer with `<layer>.R/G/B/A`
channels in a multi-layer EXR; see [docs/RENDER.md](RENDER.md) for the full
render settings and AOV guide.

`all` expands to every AOV in the table order above. Names are
case-insensitive; `six_point` is accepted as an alias of `six-point`, and the
manifest and file names always use `six-point`. Repeats are removed, keeping
the first position asked. A comma list is accepted inside one value.

Files are named:

```
<beauty stem>_<aov>.png
plume_0000_density.png
plume_0000_temperature.png
plume_0000_fuel.png
plume_0000_velocity.png
plume_0000_pressure.png
plume_0000_six-point.png
```

AOVs are written for every frame the run writes, including joined formats
(flipbook, GIF, MP4) where the beauty pass is one file. With `--format
exr-layers` the beauty pass and every selected AOV are written as named layers
in one EXR; with no `--aov` the ten core AOVs are written. With `--format exr`
the beauty stays EXR and the AOVs are PNG beside it. The same scene and
settings produce byte-identical AOV files on every run.

### Export manifest

The run's `manifest.json` gains an `aovs` list, one object per AOV, in write
order:

```json
{
  "aovs": [
    {
      "name": "density",
      "frames": 2,
      "paths": ["plume_0000_density.png", "plume_0001_density.png"]
    }
  ]
}
```

`frames` is the number of files written for that AOV and `paths` are relative to
the run folder. Every AOV file is also listed in `files` with its frame number,
byte size and checksum, so `file_count` and `bytes` include them. A manifest
from an older run without AOVs loads with an empty list.

### Command line

The headless `render` command takes a repeatable `--aov <name>` (or
`--aov=name`):

```sh
openember-cli render --project shots/fire.ember --frame 0..7 \
  --out renders/fire --format png --resolution 640x360 \
  --aov density --aov temperature --aov fuel \
  --aov velocity --aov pressure --aov six-point
openember-cli render --project shots/fire.ember --frame 0..7 \
  --out renders/fire --aov all --json
```

The JSON result names the AOVs in `aovs` and each AOV file has its own entry
in `files` with an `aov` field. AOVs need a GPU or software Vulkan adapter;
the no-adapter CPU fallback says so with a clear error. Unknown names are
rejected before a frame is written, and the error lists the supported names.

The app's `--export <kind>` flags and the environment variable
`OPENEMBER_EXPORT_AOVS` (comma, space or semicolon separated) use the same
names and expansion:

```sh
openember --export sequence --aov density --aov velocity --out out/plume
OPENEMBER_EXPORT_AOVS=density,temperature,velocity openember --export sequence --out out/plume
```

The Export window has an **AOVs** grid row with one checkbox per AOV; the
selected names are saved in the project's export settings.

### MCP

The `render` MCP tool has the matching `aov` argument. It accepts one string or
an array of strings:

```json
{ "project": "shots/fire.ember", "frame": "0..7", "out": "renders/fire", "aov": ["density", "velocity"] }
{ "project": "shots/fire.ember", "frame": "0..7", "out": "renders/fire", "aov": "all" }
```

## Render settings

The **Render Settings** window is one shared place for these rows and edits the
Render node of the project as a normal undoable document edit. Every row also
round-trips through the project file and the `openember-cli render settings`
command.

### Volumetric light

The first Volumetric Light node in the graph, or an Add button that adds and
wires one. Up to four wired lights reach the renderer.

| Setting | Default | Range / choices |
| --- | --- | --- |
| Light on | on | on / off |
| Light type | point | Point / Directional |
| Colour | 1.0, 0.72, 0.42 | 0..1 per channel |
| Intensity | 2.5 | 0..50 |
| Shadow density | 1.0 | 0..4 |
| Angle (directional) | 0.0 | 0..89 degrees; 0 is no cone |
| Falloff (point) | 2.0 | 0.05..20 metres |
| Position (point) | 0.0, 0.1, 0.0 | metres from the box centre |
| Direction (directional) | 0.35, -1.0, 0.2 | travel direction toward the smoke |

### Shadows and self-shadow

| Setting | Default | Range / choices |
| --- | --- | --- |
| Shadows | on | on / off; the key light casts a shadow through the smoke |
| Shadow strength | 1.0 | 0..4 |
| Self shadow | on | on / off; thick smoke darkens its own interior |
| Self-shadow strength | 1.0 | 0..1 |
| Self-shadow steps | 8 | 0..32 |
| Light march steps | 40 | 0..128 |

### Scattering

| Setting | Default | Range / choices |
| --- | --- | --- |
| Scattering | on | on / off |
| Scatter amount | 1.0 | 0..4 |
| Scatter colour | 1.0, 1.0, 1.0 (white) | 0..1 per channel; tints the light the smoke scatters |
| Anisotropy | 0.0 | -0.99..0.99; 0 keeps the symmetric phase, positive bends forward, negative bends backward with a Henyey-Greenstein lobe |

White scatter colour and zero anisotropy pack the exact default look, so the
golden look hash and full hash hold at defaults.

### Emission ramp

The emission ramp maps a colour over temperature or density. It is applied to
the fire emission when switched on and replaces the blackbody/ramp colours at
the sample. The four stops are `[r, g, b, position]` with position 0..1, kept
in order. The gradient editor draws the ramp as a bar, selects the nearest
stop on click, drags it along the bar, and edits the selected stop's colour and
position below; the numbered buttons pick a stop directly.

| Setting | Default | Range / choices |
| --- | --- | --- |
| Emission ramp | off | on / off |
| Mapped over | temperature | Temperature / Density |
| Stop 1 | 0.0, 0.0, 0.0 at 0.0 | 0..1 colour, 0..1 position |
| Stop 2 | 1.0, 0.28, 0.05 at 0.35 | same |
| Stop 3 | 1.0, 0.62, 0.18 at 0.70 | same |
| Stop 4 | 1.0, 0.95, 0.85 at 1.0 | same |

### Density ramp

The density ramp colours the smoke over density when switched on, using the
same four-stop representation and the same gradient editor. Density is divided
by 2 and clamped to 0..1 before the ramp lookup. The density ramp and scatter
colour/anisotropy live in otherwise unused lanes of the frozen look block, so
turning them on never moves the default hash.

| Setting | Default | Range / choices |
| --- | --- | --- |
| Density ramp | off | on / off |
| Stop 1 | 0.06, 0.07, 0.09 at 0.0 | 0..1 colour, 0..1 position |
| Stop 2 | 0.42, 0.46, 0.52 at 0.35 | same |
| Stop 3 | 0.82, 0.85, 0.90 at 0.70 | same |
| Stop 4 | 1.0, 1.0, 1.0 at 1.0 | same |

### Motion blur

| Setting | Default | Range |
| --- | --- | --- |
| Motion blur | 0.0 | 0..4 |
| Shutter angle | 180.0 | 0..360 degrees |
| Motion samples | 4 | 1..16 |
| MV outer blur | 0.0 | radius in pixels |
| MV inner blur | 0.0 | radius in pixels |

### Tone mapping and bloom

| Setting | Default | Range / choices |
| --- | --- | --- |
| Preset (tonemap) | ACES | Linear / Filmic / ACES |
| Exposure | 1.2 stops | -8..8 |
| Gamma | 2.2 | 0.6..4.0 |
| Bloom strength | 0.25 | 0..2 |
| Bloom threshold | 1.2 | 0..4 |
| Bloom radius | 1.0 | 0..4 |

### CLI and MCP for render settings

`openember-cli render settings <project> [field=value ...] [--json]` reads
every field, and writes the fields given as assignments (saved in place, or
with `--out <path>`). New in 0.43.0:

- `scatter_color=0.9,0.95,1.0`
- `scatter_anisotropy=0.35` (clamped to -0.99..0.99 by the look)
- `emission_ramp_on=true|false`
- `emission_source=temperature|density`
- `emission_ramp=r,g,b,pos;r,g,b,pos;r,g,b,pos;r,g,b,pos` (four stops, positions clamped 0..1)
- `density_ramp_on=true|false`
- `density_ramp=r,g,b,pos;r,g,b,pos;r,g,b,pos;r,g,b,pos`

Example:

```sh
openember-cli render settings shots/fire.ember \
  shadows=false shadow_strength=0.5 \
  scatter_color=0.8,0.9,1.0 scatter_anisotropy=0.4 \
  density_ramp_on=true \
  density_ramp="0.1,0.1,0.2,0;0.4,0.5,0.7,0.35;0.8,0.9,0.9,0.7;1,1,1,1" \
  tonemap=filmic exposure=1.5 gamma=2.2 --json
```

The matching `render settings` MCP tool takes the same `field=value`
assignments as its `assignments` array and returns the same JSON.

## Defaults and golden hashes

The 488-float look block is frozen at its length. Default values pack exactly
as before: look hash `0x48a7b2e9b41e16c4` over the first 372 floats and full
hash `0xef27bc9c0005b1fe` over all 488 floats. The new rows use spare lanes
that were always zero and leave the defaults bit-identical.
