# Node examples

Every OpenEmber node kind has one small example project under
`assets/examples/nodes/`. Each file is a full `.ember` project with a
Simulation node, a Render node, the example node, and only the supporting
nodes it needs. Open a file with **File > Open project** and press **Space**
to play it. Paths inside the import examples are relative to the repository
root, the same folder the app uses for built-in assets. The test
`crates/openember-graph/tests/node_examples.rs` checks that all 50 files
exist, parse and compile.

The examples use a small 48³ grid and one plume so they load fast. The
viewport column says what the node adds on top of that base plume.

| Example | Node | What it does | Inputs | Outputs | What to look for in the viewport |
| --- | --- | --- | --- | --- | --- |
| `simulation.ember` | Simulation | Holds the solver settings: grid, substeps, frame rate, buoyancy, vorticity, dissipation and bounds. | Emitter, Force, Collider, Mask | Simulation | The base smoke plume rises from the bottom; the bounds cube and stats show the 48³ grid. |
| `emitter.ember` | Emitter | Injects fuel and temperature from its linked shape into the solver. | Shape, Force, Mask, Modulator | Emitter | A warm plume leaves the small sphere at the bottom and rises through the box. |
| `particle_emitter.ember` | Particle Emitter | Emits a cloud of small puffs that render as soft sprites and write into the volume fields. | Shape, Force, Mask, Modulator | Emitter | Warm round sprites rise from the sphere, shrink and fade over life. |
| `burst.ember` | Shapes: Burst | Sends one packet of particles into the volume at a chosen time. | Shape, Modulator | Emitter | After the burst time, a dense puff packet appears near the bottom and rises. |
| `export_particles.ember` | Export: Particles | Writes the particle stream to JSON or CSV frames when exported. | none | none | No geometry of its own; the base plume stays visible and the node card shows `particles · frames · json`. |
| `modulator.ember` | Modulator | Produces a time-varying number and drives another node's parameter. | Modulator | Modulator | No own shape; the emitter's rate changes smoothly with the modulator curve. |
| `mod_constant.ember` | Modulator: Constant | Holds one constant value over the timeline. | none | Modulator | The emitter stays steady; the node card reads `constant 0.50`. |
| `mod_cycle.ember` | Modulator: Cycle | Repeats its input value on a fixed frame period. | Modulator | Modulator | The emitter repeats a 30-frame cycle as the playhead moves. |
| `mod_combine.ember` | Modulator: Combine | Blends two modulator inputs with mix, add, multiply or max. | Modulator | Modulator | The emitter follows the combined value of the two constants; no new geometry. |
| `mod_adsr.ember` | Modulator: ADSR | Shapes a number with attack, decay, sustain and release. | none | Modulator | The emitter swells once and then settles as the envelope runs. |
| `oscillator.ember` | Oscillator | Produces a repeating wave with rate, amplitude, phase and offset. | Modulator | Modulator | The emitter pulses smoothly in a sine wave over the timeline. |
| `shape.ember` | Shape | A reusable primitive: box, sphere, cylinder, cone, torus, plane or capsule, with optional holes and falloff. | Modulator | Shape | The sphere source sits at the bottom of the box; the plume rises from it. |
| `shape_transform.ember` | Shape: Transform | Moves, turns and scales the shape linked to it. | Shape | Shape | The source sphere is shifted right, turned and enlarged; the plume starts from its new spot. |
| `shape_blend.ember` | Shape: Blend | Combines two linked shapes with union, intersect, subtract or smooth blending. | Shape | Shape | Two overlapping spheres merge into one wider source; the plume base is wider. |
| `shape_modifier.ember` | Shape: Modifier | Inflates, sharpens or clips the surface of the linked shape. | Shape | Shape | The source sphere is slightly larger with a sharper edge; the plume leaves a fuller base. |
| `shape_noise.ember` | Shape: Noise | Roughens the linked shape with seeded 3D noise. | Shape | Shape | The source sphere looks bumpy and the plume base is uneven. |
| `force.ember` | Force | Moves smoke with wind, vortex, drag, turbulence, line, toroidal, point, vector field or vorticles. Wind, Vortex and Drag have full General and Transform rows (strength, direction/axis, radius, pull, rotation, box, falloff mode, channel mask, mode) and draw an arrow, ring/axis or box in the viewport. | Shape, Force, Mask, Modulator | Shape, Force, Mask, Modulator (chain) | The wind force bends the plume to the right (+x); the force gizmo shows its arrow, ring or box for the chosen kind. |
| `collider.ember` | Collider | Marks a box, sphere, plane, cylinder or mesh as solid so smoke cannot enter it. General, Transform, Physics and Visuals include Open face/Open side, Normal, Thickness, Gravity, Mesh file/scale/inside, Repulsion, Friction, Ignore collisions, Show collider and Collider color. | Shape | Collider | A low box barrier blocks and splits the rising plume; smoke flows around its top and sides. |
| `cylinder_collider.ember` | Cylinder Collider | A cylinder-shaped solid collider along its chosen axis. | Shape | Collider | The column in the lower box pushes the smoke around it; a clear gap appears inside the cylinder. |
| `volume_mask.ember` | Mask | Scales or cuts one field inside a shape with an optional soft edge. | Shape, Mask | Mask | A sphere-shaped region cuts density; the plume looks thinner inside that ball. |
| `colour_ramp.ember` | Colour Ramp | A ramp of colour stops that adds or reads colour along age, density, temperature or speed. | Colour | Colour, Gradient | The smoke takes the warm ramp colours from dark red to orange instead of the default look. |
| `gradient_map.ember` | Gradient Map | Maps a linked colour ramp onto the render colour. | Colour | Colour | The plume shows a dark-blue-to-orange gradient driven by the ramp. |
| `colour_adjust.ember` | Colour Adjust | Changes hue, saturation, brightness and contrast of the linked colour. | Colour | Colour | The colour ramp on the plume is shifted in saturation and brightness. |
| `colour.ember` | Color | A flat colour used for the smoke shading. | Colour | Colour | The whole plume takes a warm orange tint. |
| `colour_selector.ember` | Color: Selector | Picks one colour at a position along a linked gradient or the built-in ember ramp. | Colour, Gradient | Colour | The plume takes the warm colour at position 0.60 of the three-stop ramp. |
| `point_light.ember` | Point Light | A small light inside the volume with radius, falloff, colour and intensity. | Scene | Scene | A warm bright patch appears near the light position; smoke close to it is lit more. |
| `spot_light.ember` | Spot Light | A cone of light from one point toward a target or angle. | Scene | Scene | A cone of light brightens the smoke where it points, with darker smoke outside the cone. |
| `volume_light.ember` | Volumetric Light | A point or directional light that shines through the smoke: colour, intensity, position or direction, falloff or angle, and shadow density. | Scene | Scene | A warm point light inside the plume lights the smoke around it and casts a soft shadow behind dense regions. |
| `directional_light.ember` | Directional Light | A key light from one direction, like the sun. | Scene | Scene | The plume has a lit side and a shadow side from the key direction. |
| `ambient.ember` | Ambient | Adds light from every side to lift the shadows. | Scene | Scene | The dark side of the plume is brighter and more even; shadows are softer. |
| `camera.ember` | Camera | The lens the viewport and export look through: position, target, field of view and the Backplate rows (plate, top/bottom colours, gradient). | Scene | Scene | The framing, lens and background plate follow the camera node; the camera gizmo marks its position. |
| `camera_look_at.ember` | Camera: Look At | Sets the point the camera aims at. | Scene | Scene | No shape of its own; the camera aim point and gizmo stay centred on the target. |
| `tone_curve.ember` | Tone Curve | Exposure, contrast and filmic tone curve of the final image. | Scene | Scene | The plume's highlights and contrast change with the tone curve; the image looks filmic. |
| `skybox.ember` | Skybox | Draws the sky or background behind the volume: atmosphere, uniform, shade or none. | Scene | Scene | A sky background appears behind the plume instead of the flat dark background. |
| `ground.ember` | Ground | Adds the floor plane, its shadow and its look under the simulation box. | Scene | Scene | A floor and contact shadow appear under the plume at the bottom of the box. |
| `volume_shade.ember` | Volume Shade | Full eight-tab material of the smoke: Lighting, Scattering, AO (adv), Emissive Masking, Flames, Smoke, Fuel and Rendering rows on the node. | Scene | Scene | The plume edges and self-shadowing change as the volume shading settings apply. |
| `blur.ember` | Blur (merged) | Softens density and temperature with a radius and one to three passes. | Simulation, Volume | Volume | The plume edges look softer and smoother than the sharp solver output. |
| `remap.ember` | Remap (merged) | Stretches density between low and high levels and cuts thin haze. | Simulation, Volume | Volume | Thin smoke at the edges disappears while the dense centre stays strong. |
| `transform.ember` | Transform (merged) | Moves, turns and scales the whole volume inside the box. | Simulation, Volume | Volume | Identity in this example, so the plume matches the base; change the values to shift it. |
| `blend.ember` | Blend (merged) | Combines two solver volumes with mix, add, max or multiply. | Volume, Simulation | Volume | Two plumes combine into one render pass, each with its own solver. |
| `volume_blur.ember` | Volume Processing: Blur | Split EmberGen-style Post Process tab: mode None/Motion Blur/Sharpen/Dilate, Motion blur intensity, per-channel styles, sharpen/dilate arrays and softness. | Simulation, Volume | Volume | With the default neutral rows the plume matches the base; set Motion Blur or Sharpen to soften or crisp the volume. |
| `volume_remap.ember` | Volume Processing: Remap | Split EmberGen-style Post Modulation tab: Active, source, noise rows, constant, target, operator, ranges, interpolation, 4-point curve and masking source/range. | Simulation, Volume | Volume | The remap curve shapes density in the viewport and render; neutral by default. |
| `volume_transform.ember` | Volume Processing: Transform | Transform rows plus the full Slicing Mask tab: slice on/off, offset, width, ramp and axis. | Simulation, Volume | Volume | Turn on slicing to crop the volume along X, Y or Z; neutral by default. |
| `volume_blend.ember` | Volume Processing: Blend | Enabled, mode, factor and Smoke/Temperature/Age channel switches for combining two solver volumes. | Volume, Simulation | Volume | Two plumes combine into one render pass, each with its own solver. |
| `import.ember` | Import | Reads an OBJ mesh and/or a VDB volume from files; the mesh can act as a shape or collider. Animations, Playback, Rendering, Control and Mask rows read OBJ frame sequences, advance them with scene time, draw the shaded mesh and gate injected density and temperature. | none | Shape, Collider, Volume | Smoke rises from the imported funnel mesh; its shaded mesh and outline mark the source. |
| `mesh_import.ember` | Mesh Import | Uses an OBJ mesh file as a solid or as an emitter surface. Animations reads OBJ sequences (`{frame}` or `_0000` suffix; frames 0–240), Playback runs Loop/Once/PingPong with fps, rate and offset, Rendering draws shaded triangles with wireframe, colour and opacity, and Mask gates emission. | none | Shape, Collider | Smoke leaves the surface of the imported chalice mesh; the shaded mesh and wireframe are visible, and the animated pulse sequence grows and shrinks with the timeline. |
| `vdb_import.ember` | VDB Import | Reads a VDB grid file and places it in the box as a scene volume. | none | Scene | The imported VDB plume volume appears through the render chain beside the live solver plume. |
| `camera_import.ember` | Camera Import | Reads a camera position, target and field of view from a small JSON file. | none | Scene | The view matches the framing in `assets/cameras/shot.json`; the camera gizmo shows that pose. |
| `midi_import.ember` | MIDI Import | Reads a MIDI file and routes note channels to simulation values. | none | Scene | As the timeline plays, channel values from `pulse.mid` pulse the emission or other routed value. |
| `render.ember` | Render | Final look of the volume: ramp, emission, exposure, bloom, lights, pass and output. | Simulation, Volume, Colour, Scene | none | The full graded look: warm fire core, shaded smoke, bloom and soft background. |

## Example contents

- All examples use the full project format (`format: "ember-project"`,
  project version 4, document version 3) and load with old and current builds.
- The target node is wired into the Simulation or Render node where it has
  pins. Nodes without inputs or outputs, such as `Export: Particles`, load
  beside the base plume so the app still has a valid scene to render.
- External paths point to assets that ship with the repository:
  `assets/meshes/funnel.obj`, `assets/meshes/chalice.obj`,
  `assets/exports/plume_vdb/plume_0040.vdb`, `assets/cameras/shot.json` and
  `assets/midi/pulse.mid`.

## Browser evaluation notes (0.71.0)

- `volume_remap`: the `Vorticity` source (desktop `ModSource::Vorticity`,
  `vp_source` code 6) reads the live last-projection pressure magnitude from
  the WebGL 2 packed velocity alpha channel; raw WebGL 1 reads 0.
- `volume_blend` / `blend`: the second operand is the processed volume at the
  Blend step; with one web solver volume the `Mix` and `Max` modes self-blend
  and keep the first operand, while `Add` and `Multiply` act on the processed
  field.
- `modulator` generic node: `Constant`, `Oscillator`, `Cycle`, `Math`,
  `Time shift`, `Combine` and `ADSR` are evaluated in the browser with the
  desktop formulas, including Source remap before the range clamp; the
  active volume processing chain runs in the solver Web Worker (main-thread
  fallback only for `?worker=0`) and is skipped above 64³.
- `render` Pressure AOV: multi-domain composite and picked-domain pressure
  are packed from each domain solver; the Boxes view packs zero pressure.
