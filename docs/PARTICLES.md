# Particles

The Particle Emitter has the ten EmberGen tabs: **Emission, Transform, Freeze,
Life, Initial forces, Active forces, Collisions, Shape, Rendering, Injection**.
Every numeric row has a keyframe diamond, a curve and a reset/randomize menu.
The example project is `assets/examples/particles.ember`.

![Particle Emitter tabs and Emission rows](../assets/screenshots/ui_particle_tabs_020.png)

![Soft round particle sprites in the viewport](../assets/screenshots/ui_particle_sprites_020.png)

## Emission

| Row | Unit | What it does |
| --- | --- | --- |
| Continuous emission | on/off | Steady stream of puffs. |
| Burst emission | on/off | One-shot puff release at Burst time. |
| Burst size | puffs | Number of puffs in the burst. |
| Emission Rate | puffs/s | Puffs born each second; the live count is rate × life. |
| Jitter Distance | metres | Random scatter around the birth point. |
| Spawn on surface | on/off | Birth only on the edge of the box or sphere. |
| Emission style | Regular / Entangled / Clumped | Layout of the emitted puffs. |
| Entanglement count | pairs | Puffs grouped in Entangled mode. |
| Clumped count | puffs | Puffs grouped per clump. |
| Clump size | metres | Radius of one clump. |
| Sub-frame emission | on/off | Samples the stream between frames for fast motion. |
| Seed | integer | Changes every random choice; the same seed repeats the cloud. |

## Transform

Position X/Y/Z in metres from the box centre, Rotation X/Y/Z in degrees and
Scale as a multiplier of the spawn shape.

## Freeze and Life

- **Emit frozen particles**: puffs hold at their birth position and inject
  nothing into the solver until they unfreeze.
- **Pause until unfreeze**: the puff's age and life stay at birth while frozen.
- **Unfreeze min simulation force**: local simulation-force strength above
  which a frozen puff releases; 0 disables.
- **Unfreeze min particles force**: the same threshold for particle forces.
- **Unfreeze on collision**: release on contact with a collider.
- **Unfreeze on mask**: release inside a linked Volume Mask shape.
- **Freeze threshold**: speed in metres per second below which a moving puff
  stops and holds its position; 0 disables the speed hold.
- **Unfreeze threshold**: the held puff moves again when its speed rises above
  this value. A zero row uses the freeze threshold, and a value below the
  freeze threshold is clamped up to it. Forces, gravity and drag still update
  the velocity of a held puff, so an accelerating force can release it.
- **Lifetime limits / min limit**: seconds. A non-zero min limit gives a random
  life between min and max.
- **Timing randomness**: 0 to 1 of a birth spacing.

## Initial forces

| Row | Unit | What it does |
| --- | --- | --- |
| Initial speed Type | None / Axis / Cone / Range | How birth speed is chosen. |
| Speed scale | m/s | Multiplier of the speed along Velocity X/Y/Z. |
| Velocity X/Y/Z | direction | Birth axis; its length sets the axis speed. |
| Min speed / Max speed | m/s | Speed range for Range and Cone types. |
| Cone spreading | degrees | Half-angle of the birth cone. |
| Cone filling | 0 to 1 | Fraction filled near the cone centre. |

## Active forces and collisions

Each Force node also has a **Mode** row: **volume** (solver only), **particles**
(puffs only) or **volume and particles** (the default, and what older files
read as).

- **Velocity damping**: s⁻¹. Drag that slows puffs over time.
- **Gravity multiplier**: multiplier of the simulation gravity.
- **Particles bounciness**: 0 to 1. Restitution at a boundary.
- **Particles friction**: 0 to 1. Tangential speed kept on bounce.
- **Non ground bounds**: Ignore / Stop / Bounce / Kill at the box edge.
- **Ground bound**: the same choices for the box floor.
- Colliders from the graph (box, sphere, plane, cylinder, mesh) and their
  Bounce, Friction and Kill on contact rows act on puffs. A mesh collider loads
  its OBJ through the Import node's `openember_mesh` loader, relative to the
  project folder, and puffs sweep against its actual triangles with the
  collider's own restitution and friction; primitive collider shapes use an
  analytic proxy. Stable at 128³ and 256³ with no tunnelling in the tests.
- A mesh collider with **Show in viewport** draws its cached OBJ edges as a
  wire shape in the viewport (up to 4000 edges), the same triangles the puff
  sweep uses; a mesh collider without an OBJ keeps its primitive proxy shape.

Force nodes linked to the Simulation also move puffs, with EmberGen names:

| Force | Strength unit | Extra rows |
| --- | --- | --- |
| Wind | m/s² | Direction, box, falloff. |
| Vortex | m/s² | Axis, Radius (m), Pull (−1 to +1), box, falloff. |
| Drag | s⁻¹ | Box, falloff. |
| Turbulence | m/s² | Scale (m), Speed (cycles/s), Octaves, Seed. |
| Point | m/s² | Position, box, falloff. Falloff modes: linear, smooth, inverse square. |
| Line | m/s² | Direction, Segment length, Radius, falloff. |
| Toroidal | m/s² | Axis, Radius, Swirl, Pull. |
| Vector Field | m/s² | Size (scale), Seed; fixed seeded trilinear noise direction, same every frame. |
| Vorticles | m/s² | Vorticles count, Seed, Size, Spin, box. |

All force kinds share the solver's falloff curves and box/region weights, and
honour the Force **Mode** row. A **volume** only force leaves puffs untouched;
a **particles** only force is skipped by the smoke solver.

## Shape

When a Shape node is wired into the emitter's Shape pin, the puffs are born on
that shape itself: its primitive kind (Box, Sphere, Cylinder, Cone, Torus,
Plane or Capsule) or resolved mesh surface samples, with the shape's position,
rotation and scale. **Spawn on surface** picks the surface or the volume. The
Shape tab shows `Linked Shape: <node name>` and hides the fallback rows below.

Without a linked Shape:

- **Spawn shape**: Point, Box, Sphere or Mesh surface.
- **Size X/Y/Z**, **Radius**: metres. **Position** and **Rotation** move and
  turn the spawn shape. For Mesh surface, a linked mesh's samples are used.
- **Size limits**: metres. **Size min limit / max limit** give a random birth
  radius between the two when non-zero.
- **Roundness** (0 to 1) and **Sharpness** (0 to 1): sprite silhouette and edge.
- **Particles render type**: camera aligned (soft card) or point (small dot).
- **Size scale by life**: four-point curve from birth to death; drag the points.

## Rendering

| Row | Unit | What it does |
| --- | --- | --- |
| Render particles | on/off | Draws the sprite pass in viewport and render. |
| Lighting | on/off | Shades the puff from the look key, ambient and point lights. |
| Sprite shadows | on/off | The puff blocks light in the ground/volume shadow pass and the volume march behind it. Older files and the node-details label "Cast Shadows" still map to this switch. |
| Shadow strength | 0 to 1 | How strongly a shadow-casting puff darkens the light pass and volume smoke behind it; 1 is the old full shadow, 0 turns the shadow off without changing the lighting switch. |
| Emissive boost | multiplier | Brightness of each sprite. |
| Display scale multiplier | multiplier | Overall sprite size. |
| Opacity | 0 to 1 | Base sprite opacity. |
| Alpha attenuation over life | 0 to 1 | Fades opacity to the end of life. |
| Color attenuation over life | 0 to 1 | Darkens colour to the end of life. |
| Particles blend type | Additive / Translucent / Translucent additive | Sprite blend mode. |
| Color over life | sRGB stops | Add or remove stops; drag stops and pick colours. |

Sprites are soft round cards, sorted back to front, and drawn in the viewport
and the beauty render pass. Additive uses One/One, Translucent uses
SrcAlpha/OneMinusSrcAlpha and Translucent additive uses SrcAlpha/One.

## Injection

**Fuel** and **Temperature** set how much each puff adds to the solver fields.

## Saving and version

All particle rows are plain fields on the Particle Emitter node, with serde
defaults. The project format stays at version 4 because the `.ember` envelope did not
change; old files load with the old defaults and the 0.29.0 unfreeze fields
save in the same file. Mesh collider triangles are rebuilt from the OBJ path at
compile time and are not saved. There is no separate bump for particle fields.

## Export Particles

The **Export: Particles** node writes the particle stream as JSON or CSV, one
file or one file per frame, for **Points** or **Full** rows. The stream uses the
same particle flight as the viewport, so the seed, forces, colliders and the
**Freeze threshold** / **Unfreeze threshold** rows change the exported
positions. A puff held below its freeze speed stays at its spawn point in the
frames; once its speed rises above the unfreeze row it moves again.

The CLI exports the same stream from an `.ember` project:

```sh
openember-cli export particles project.ember --out puffs.json --frame 30 --format json --stream full
openember-cli export particles project.ember --out puffs --range 0-24 --format csv --stream points
```

`--node` picks one Export: Particles node by name or id, `--format` is `json`
or `csv`, and `--stream` is `points` or `full`. With `--frame` or a single-frame
range and no per-frame node setting, `--out` is the exact output file; without
`--out` the node filename and format extension are used.

## Collider viewport gizmo handles (v0.55.4)

Selected colliders now have draggable viewport handles on top of the existing
outline and ground-plane move drag:

- **Move ring:** the circle at the collider centre drags it on its horizontal
  plane (X/Z), as before.
- **Resize handles:** a box shows three filled axis handles at its +X, +Y and
  +Z half extents (dragging changes `size[axis]` by twice the world drag, so
  pulling the +X handle to the right grows the box by that distance on each
  side; clamped 0.02 to 10.0 m). A sphere shows its +X radius handle (clamped
  0.01 to 5.0 m). A cylinder shows its radius handle and its Y height handle
  (`.ember` `size[1]`, clamped 0.02 to 10.0 m). Plane and mesh colliders only
  move; a mesh keeps its OBJ wire vertices.
- The same handles work for the `Collider` and `CylinderCollider` nodes. Grab
  and drag use a shared ray/axis intersection, so a drag starts only on the
  visible handle and updates the collider and its voxel field live.
- The outliner (`graph tree`, the left tree in the graph) lists colliders under
  the Colliders section, and every collider field (kind, size, radius,
  position, rotation, bounce, friction, thickness, preview and the rest) saves
  in `.ember` project JSON and scene JSON. The CLI/MCP `node` and `graph tree`
  commands read the same nodes.

Screenshot: `ui_primer_collider_handles_{dark,light}_1440x900.png` shows a box
collider with its move ring and three axis handles beside the outliner.
