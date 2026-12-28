# Node parity ledger

Canonical ledger for the EmberGen node-parity table. It records the Node
Details tab strip of every OpenEmber `NodeKind` against the tabs the EmberGen
node reference lists for the matching node (reached 2026-12-15). The reference
gives no numeric defaults, so no default was changed and the golden look hash
and the 32³ sums stay the same.

## Counts

- 45 node kinds in total.
- 32 rows matched the EmberGen tab set and order exactly before v0.34.0.
- The 0.19.0 count was 17 known differences; 4 closed in v0.29.0–v0.33.0, so
  v0.33.0 carried **13 known differences**.
- v0.34.0 closes those **13 of 13** rows one at a time with a precise reason:
  **0 known differences remain**. None was a missing EmberGen tab or control;
  every row was either an OpenEmber-only node, an umbrella node, or a tab name
  the EmberGen reference lists inline without naming the main tab. The tab
  tests in `crates/openember-app/src/graph_panel.rs` and
  `crates/openember-graph/tests/v034_parity.rs` prove the OpenEmber side of
  every closed row.

## Table

| OpenEmber node | Our tabs | EmberGen tabs | Result | Notes |
| --- | --- | --- | --- | --- |
| Simulation | Domain, Simulation, Time Control, Projection, Combustion, Dissipation, Diffusion, Vorticity, Force, Wind, Shredding, Mask | Domain, Simulation, Time Control, Projection, Combustion, Dissipation, Diffusion, Vorticity, Force, Wind, Shredding, Mask | Exact | Closed in 0.31.0: every row on the twelve tabs is wired (`SimulationParams` → `SimParams` → CPU/GPU solver, settable in the panel, `node set`, MCP and saved in `.ember`); tests `crates/openember-graph/tests/v031_parity.rs` and existing CPU/GPU solver tests. Known difference, not a subset: OpenEmber adds Burner holes, Burner spacing, Adaptive substeps and Turbulence seed (documented in `docs/NODES.md`); EmberGen rows without a matching field in the reference are not guessed. Labels renamed: Voxel count, Timestep, Projection Iterations, Smooth weight, Hourglass Filter Strength, Vorticity intensity, Large vorticity intensity, Velocity Diffusion Speed. |
| Emitter | Activity, Transform, Emission, Pressure, Forces, Visuals | Activity, Transform, Emission, Pressure, Forces, Visuals | Exact | Closed in 0.30.0: Pressure (Pressure, Pressure falloff; radial velocity push away from the shape centre in `inject.rs`) and Visuals (Show shape, Visual scale, Display color, region mask; outline and dot drawn in the viewport). Closed rows are settable in the node panel, `node set`, MCP and saved in `.ember`. Remaining subset: Activity, Transform, Emission and Forces keep their wired rows. Labels renamed: Duration of burst, Fuel, Smoke Rate, Temperature, Velocity transfer. |
| Particle Emitter | Emission, Transform, Freeze, Life, Initial forces, Active forces, Collisions, Shape, Rendering, Injection | Emission, Transform, Freeze, Life, Initial forces, Active forces, Collisions, Shape, Rendering, Injection | Exact | Closed in 0.20.0: every tab has wired rows for emission, burst, lifetime range, speed range, cone, size range and curve, colour ramp, spawn shapes, forces, analytic colliders, bounds and sprites. Open rows with reasons are in the 0.20.0 particle parity check below. Labels use Emission Rate, Jitter Distance, Seed, Lifetime limits, Speed scale, Initial speed, Active forces, Shape, Rendering, Injection. |
| Shapes: Burst | Main, Transform, Positions, Shapes | Main, Transform, Positions, Shapes | Exact | Subset; labels renamed: Shape Activity, Amount of shapes, Random seed, Trigger, Burst duration, Initial radius, Velocity injection, Range of shapes duration. |
| Export: Particles | Export, Controls | Export, Controls | Exact | Subset; labels renamed: Directory, First Frame, Num Frames, Frame Stride, Single file, Export to file. |
| Modulator | Modulator, Output | no generic Modulator node (Constant, Oscillator, Cycle, Math, Time Shift, Combine, ADSR, MIDI; Output tab documented for all) | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber-only convenience node with no EmberGen counterpart; all rows are wired and the Output tab matches the reference. Nothing left to close. |
| Modulator: Constant | Constant, Output | Constant rows inline; Output tab documented | Closed in 0.34.0 | Closed in 0.34.0: the EmberGen reference lists Constant rows inline and names no main tab, so the Constant tab is the node name and every row is wired; no EmberGen tab was left out. |
| Modulator: Cycle | Cycle, Output | Cycle rows inline; Output tab documented | Closed in 0.34.0 | Closed in 0.34.0: the EmberGen reference lists Cycle rows inline and names no main tab, so the Cycle tab is the node name; Mode 1/2/3, Frequency, Phase and Amount are wired. |
| Modulator: Combine | Combine, Output | Combine rows inline; Output tab documented | Closed in 0.34.0 | Closed in 0.34.0: the EmberGen reference lists Combine rows inline and names no main tab, so the Combine tab is the node name; all rows including Mix are wired. |
| Modulator: ADSR | ADSR, Output | ADSR rows inline; Output tab documented | Closed in 0.34.0 | Closed in 0.34.0: the EmberGen reference lists ADSR rows inline and names no main tab, so the ADSR tab is the node name; Attack, Decay, Sustain, Release and Amount are wired. |
| Oscillator | Oscillator, Output | Oscillator rows inline; Output tab documented | Closed in 0.34.0 | Closed in 0.34.0: the EmberGen reference lists Oscillator rows inline and names no main tab, so the Oscillator tab is the node name; Waveform X/Y/Z, Frequency, Amount, Phase and Temporal Offset are wired. |
| Import | Asset, Animations, Transform, Playback, Simulation, Rendering, Control, Mask | Asset, Animations, Transform, Playback, Simulation, Rendering, Control, Mask | Exact | Closed in 0.31.0: Animations, Playback, Rendering, Control and Mask share `MeshFlowParams` with Mesh Import: OBJ frame sequences, playback mode/rate/offset, shaded viewport mesh with colour and opacity, channel mask; all saved in `.ember`. Labels renamed: Filepath, Mode, Samples, Scale, Position offset, Threshold. |
| Shape | General, Transform | General, Transform (Primitive) | Exact | Subset; General holds type, size, density, temperature and emit velocity; Transform holds position, rotation and scale. |
| Shape: Transform | none | Transform (no tabs) | Exact | No tabs, like EmberGen. Rows: Position offset, Rotation, Scale, fallback shape. |
| Shape: Blend | none | Blend (no tabs) | Exact | No tabs. Rows: Mode, Weight, second shape. |
| Shape: Modifier | none | Modifier (no tabs) | Exact | No tabs. Rows: Inflate, Sharpen, Clip region. |
| Shape: Noise | none | Noise (no tabs) | Exact | No tabs. Rows: Scale, Amplitude, Seed, fallback shape. |
| Force | Line: General, Transform, Chaos, Masking; Toroidal/Noise/Point: General, Transform; Vector Field: Asset, Transform; Vorticles: Main, Transform, Position, Orientation, Life, Force, Size; Wind/Vortex/Drag: General, Transform | same tab sets for the six EmberGen force nodes | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber keeps one Force node with a kind picker where EmberGen has separate force nodes; every kind uses its EmberGen tab set, and Wind/Vortex/Drag rows landed in 0.31.0, so no EmberGen tab or row is missing. |
| Collider | General, Transform, Physics, Visuals | General, Transform, Physics, Visuals | Exact | Closed in 0.31.0: all four tabs have wired rows, including Open face/Open side, Normal X/Y/Z, Thickness, Gravity, Mesh file/Mesh scale/Solid inside beside Repulsion, Friction, Ignore collisions, Show collider and Collider color (`v031_parity.rs` `collider_remaining_rows_survive_a_save`, `collider_family.rs`, `collider_shapes.rs`; screenshot `ui_primer_collider_physics_{dark,light}_1440x900.png`). Labels kept as named here. |
| Cylinder Collider | General, Physics, Visuals | General, Physics, Visuals | Exact | Subset; General carries position and rotation like the reference. |
| Mask | Visual, Particles | Simulation Mask: Visual, Particles | Exact | Visual holds mask shape, position, size, distance and cut; Particles holds mask intensity and keep side. Labels renamed: Mask shape, Mask distance, Mask intensity. |
| Colour Ramp | none | Color Gradient (no tabs) | Exact | No tabs. Section renamed Color Gradient. |
| Gradient Map | none | no matching Gradient Map node | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber-only post-process node with no EmberGen counterpart; it has no tabs and its rows drive the look in the renderer. |
| Colour Adjust | none | no matching Colour Adjust node; Scene Colors is the closest | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber-only colour node; EmberGen keeps these rows in Scene Colors, which OpenEmber also has, so no EmberGen node or tab is missing. |
| Color | none | Color (no tabs) | Exact | No tabs. Row: Color, with Enabled. |
| Color: Selector | none | Color Selector (no tabs) | Exact | No tabs. Rows: Position, Picked, Enabled. |
| Point Light | none | Point (no tabs) | Exact | No tabs. Labels renamed: Light color, Light intensity, Bulb size. |
| Spot Light | none | Spot (no tabs) | Exact | No tabs. Labels renamed: Light color, Light intensity, Target position, Cone angle, Penumbra angle, Bulb size. |
| Directional Light | none | Directional (no tabs) | Exact | No tabs. Labels renamed: Light color, Light intensity, Azimuth, Elevation. |
| Ambient | none | Ambient (no tabs) | Exact | No tabs. Labels renamed: Ambient color, Ambient Intensity. |
| Camera | General, Transform, Display, Preview, Backplate | General, Transform, Display, Preview, Backplate | Exact | Closed in 0.30.0: Transform (Position, Target, wired to the look camera) and Backplate (Backplate, Backplate top, Backplate bottom, Gradient, wired to the look background) are real node fields; General has Activate, Display Field Of View and Sensor width, Preview aperture, focus and exposure. No open note remains on those tabs. |
| Camera: Look At | none | no tabs | Exact | No tabs. Labels renamed: Focus Position, Field of view, Coordinate Space, Camera Position, Camera Radius, Yaw Angle, Pitch Angle. |
| Tone Curve | none | Scene Tonemapping (tab, not a node) | Closed in 0.34.0 | Closed in 0.34.0: EmberGen has tonemapping as the Scene Tonemapping tab and OpenEmber exposes it as this node; OpenEmber's Scene panel also has the EmberGen tonemapping rows, so no control is missing. |
| Skybox | none | Skybox (no tabs) | Exact | No tabs. Labels renamed: Sky, Atmosphere color, Background color, Sky intensity. |
| Ground | none | Ground (no tabs) | Exact | No tabs. Label renamed: Ground primary color. |
| Volume Shade | Lighting, Scattering, AO (adv), Emissive Masking, Flames, Smoke, Fuel, Rendering | Lighting, Scattering, AO (adv), Emissive Masking, Flames, Smoke, Fuel, Rendering | Exact | Closed in 0.30.0: all eight tabs have their full wired rows on the node (`ShadeParams`, 79 fields; Lighting, Scattering, AO (adv), Emissive Masking, Flames, Smoke, Fuel, Rendering), mapped to the look in `scene_map::apply`, settable in the node panel, `node set`, MCP and saved in `.ember`. A default Volume Shade node leaves the golden look hash and 32³ sums unchanged. |
| Blur | Post Process (merged) + Volume Processing: Blur (split, 0.32.0) | Volume Processing: Post Process, Post Modulation, Slicing Mask | Exact | Closed in 0.32.0: the merged Blur node is kept unchanged. The new `Volume Processing: Blur` node carries the full EmberGen Post Process tab (mode None/MotionBlur/Sharpen/Dilate, Motion blur intensity, per-channel styles, sharpen/dilate arrays, softness) and drives the volume look and viewport. Proof: `crates/openember-graph/tests/v032_parity.rs`, `crates/openember-app/src/volume_ops.rs`; screenshot `ui_primer_volume_blur_{dark,light}_1440x900.png`. |
| Remap | Post Modulation (merged) + Volume Processing: Remap (split, 0.32.0) | Volume Processing: Post Process, Post Modulation, Slicing Mask | Exact | Closed in 0.32.0: the merged Remap node is kept unchanged. The new `Volume Processing: Remap` node carries the full Post Modulation tab (Active, source, noise rows, constant, target, operator, input/output ranges, interpolation, 4-point curve, masking source and range) and drives the volume look. Proof: `v032_parity.rs`, `volume_ops.rs`; screenshot `ui_primer_volume_remap_{dark,light}_1440x900.png`. |
| Transform | Post Process (merged) + Volume Processing: Transform (split, 0.32.0) | Volume Processing: Post Process, Post Modulation, Slicing Mask | Exact | Closed in 0.32.0: the merged Transform node is kept unchanged. The new `Volume Processing: Transform` node carries the Transform rows plus the full Slicing Mask tab (slice on/off, offset, width, ramp, axis) and drives the volume look and viewport. Proof: `v032_parity.rs`, `volume_ops.rs`; screenshot `ui_primer_volume_transform_{dark,light}_1440x900.png`. |
| Blend | Blend (merged) + Volume Processing: Blend (split, 0.32.0) | Blend (Shapes) or Volume Processing (no tabs matching) | Exact | Closed in 0.32.0: the merged Blend node is kept unchanged. The new `Volume Processing: Blend` node adds Enabled, mode, factor and Smoke/Temperature/Age channel switches driving `blend.wgsl`; EmberGen has no separate Blend tab set in Volume Processing, so the split node is the OpenEmber form. Proof: `v032_parity.rs`, `crates/openember-app/src/blend_map.rs`, `blend_gpu.rs`; screenshot `ui_primer_volume_blend_{dark,light}_1440x900.png`. |
| Mesh Import | Asset, Animations, Transform, Playback, Simulation, Rendering, Control, Mask | Asset, Animations, Transform, Playback, Simulation, Rendering, Control, Mask | Exact | Closed in 0.31.0: Asset, Transform, Simulation, Control and the shared `MeshFlowParams` tabs (Animations, Playback, Rendering, Mask) are wired. OBJ frame sequences read from disk, playback Loop/Once/PingPong with fps, rate and offset, the current frame compiles into emitters and colliders, the viewport draws shaded triangles with wireframe/colour/opacity, and masks gate emission density and temperature; the 0.32.0 Velocity gate (`mask_velocity`, default on) also gates injected velocity per axis through Mask velocity X/Y/Z (`MeshShape.velocity_mask`, applied in `inject.rs`). Proof: `v031_parity.rs`, `v032_parity.rs`, `import_files.rs` animation test, screenshots `ui_primer_mesh_animation_{dark,light}_1440x900.png`, `ui_primer_mesh_rendering_{dark,light}_1440x900.png` and `ui_primer_mesh_mask_velocity_{dark,light}_1440x900.png`. |
| VDB Import | Asset | no VDB Import node listed | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber-only separate VDB node (EmberGen imports VDB through Import); it has one wired Asset tab and OpenEmber's Import node also keeps its VDB grid rows. |
| Camera Import | Asset, Transform, Display | no Camera Import node listed | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber-only camera file node; EmberGen's Camera has no import tab in the reference, so this is an extra node with its wired Asset, Transform and Display tabs, not a missing tab. |
| MIDI Import | MIDI, Output | MIDI (Modulators; rows inline; Output tab documented) | Closed in 0.34.0 | Closed in 0.34.0: the EmberGen reference lists MIDI rows inline under Modulators and names only Output, so the MIDI tab is the node name and all MIDI and Output rows are wired. |
| Render | Render Passes, Export, Render Settings | Render Passes, Export, Render Settings | Exact | Order fixed to EmberGen. Render Passes holds pass rows; Export holds exposure, glow, grade and layer rows; Render Settings holds the volume look. Labels renamed: Exposure adjustment, Gamma adjustment, Shadowing intensity, Particles Occlude Volume, Volume Occlude Particles, Smoke range min/max, Flames range min/max, Fuel density min limit/scale. |

## Full product and surface parity ledger

The node-tab ledger above proves parameter-tab correspondence for NodeKind entries, not complete EmberGen product parity. This section records wider workflows and boundaries between native app, web build, CLI, MCP, project formats, render farm and Blender bridge.

### Status rules
- **Implemented:** exact scope wired end to end with tests or reproducible proof.
- **Partial:** usable subset exists; name missing physics, UI, output, surface or interoperability behavior.
- **Planned:** roadmap item only.
- **Unverified:** source/docs do not prove the claim on claimed hardware/app/platform.
- **Different by design:** intentional difference; document user-visible consequence.

Matching node names or tabs do not prove matching simulation physics, visual output, renderer quality or production workflow.

### Product surfaces

| Surface | Responsibility | Required evidence |
|---|---|---|
| Native desktop | Graph editing, simulation preview, node controls, timeline, viewport, render settings, project manager, queue and preferences | Real interaction, project round trips, screenshots and GPU/CPU tests |
| Browser app | Browser-supported graph, viewport and project workflows | Real browser automation, console checks, WebGL capability tests, file picker/download and responsive checks |
| Core/solver | Domains, emitters, particles, fields, forces, masks, colliders and render data | Deterministic fixtures, golden hashes, numerical invariants and CPU/GPU comparisons where promised |
| CLI | Project/scene operations, rendering, exports, benchmark, queue and farm | CLI integration tests, structured JSON, exit/error codes and output validation |
| MCP | Agent-accessible command table | CLI schema parity, real tool calls, bounded path tests and structured results |
| Project formats | .ember, .oeg, presets, caches and render-job files | Versioned migration tests, round trips and recovery from partial/corrupt inputs |
| Render/export | PNG sequences, flipbooks, GIF/MP4, EXR/AOV and OpenVDB | Independent readers, frame continuity, metadata/channel checks and actual playback/import |
| Render farm | Headless workers, queue persistence, retry/resume and result collection | Multi-process, crash/restart, idempotency, output-hash and security tests |
| Blender bridge | Transfer supported scene/volume/render data into Blender | Named Blender version and script/API verification; file validity alone is not proof |

### End-to-end workflow matrix

| Workflow | Required lifecycle | Parity evidence |
|---|---|---|
| Scene authoring | Create project → add/connect nodes → edit parameters → validate → save/reopen | Graph tests, wiring tests, undo/redo and project round trip |
| Emitter setup | Choose shape/source → configure activity, transform, emission, pressure, forces, visuals and masks → simulate | Parameter-to-solver wiring tests, shape fixtures and viewport proof |
| Simulation | Set domains/bounds/grid/timestep/substeps/projection/combustion/dissipation/diffusion/vorticity/forces → run/scrub → cache/reopen | Deterministic CPU fixtures, GPU tolerance rules, stability and cache invalidation |
| Particle workflow | Spawn/advect/freeze/collide/light/shadow/export | Count/lifetime/attribute tests, collision fixtures and stream validation |
| Graph authoring | Add/search/connect/reorder/duplicate/delete; edit; undo/redo; copy/paste where supported | Graph invariants, shortcut tests and persistence |
| Animation | Key parameters/camera → edit curves → scrub/loop → render animation | Key evaluation, interpolation, frame-rate, camera and repeatability tests |
| Render look | Camera/lighting/volume/tone mapping/bloom/motion blur/passes/AOVs → preview → final render | Golden/numeric image tests, colour-space and pass/channel validation |
| Project/preset library | Browse/create/open/save/delete projects, presets and examples | File integrity, path safety, metadata and UI/CLI/MCP coverage |
| Queue/farm | Enqueue → persist → dispatch → monitor → cancel/retry/resume → collect output | Crash/restart, duplicate prevention, worker isolation and output validation |
| VDB | Import/read/write grids → inspect metadata → export frames → reopen externally | Grid name/type/transform/bounds checks and independent reader |
| Blender | Export/bridge supported assets → invoke integration → inspect result | Named Blender version; unsupported nodes/fields stated |

### Capability-family coverage

| Family | Dimensions to audit | Boundary |
|---|---|---|
| Graph/editor | Creation/search/connection validation, parameter widgets, selection, undo/redo, navigation, copy/paste, persistence | UI resemblance does not prove all commands/hotkeys |
| Solver | Grid layout, units, timestep, substeps, projection, advection, dissipation, combustion, vorticity, turbulence, boundaries | Compare equations/behavior, not labels |
| Emitters | Shape, transform, rate/density, temperature/fuel/velocity, pressure, animation, masks, multi-emitter blend | Trace every visible parameter to injected values |
| Forces/modulators | Wind, vortex, drag, noise, oscillators, overrides, time and domain scope | State grid-field vs particle operation |
| Particles | Spawn, forces, collision, freeze, lighting, shadows, sprites and export | Do not imply a full particle DCC system |
| Rendering | Volume shading, emission, absorption, scattering, shadows, camera, background, tone mapping, bloom, motion blur, AOVs, encoders | Separate viewport preview from final render and playback |
| Animation | Parameter/camera keys, interpolation, curve editor, frame range, playback, turntable, animated export | List unsupported channel/interpolation modes |
| Formats | .ember, .oeg, presets, PNG/EXR/MP4/GIF/flipbook/VDB/particle streams | Document lossy conversions and unsupported metadata |
| Automation | CLI, JSON, MCP, queue workers and Blender scripts | Shared command code is not browser parity |
| Workbench | Spectrum 2 tokens/primitives, density/theme states, component workbench and design audit | Visual audit is separate from functional parity |

### Surface coverage matrix

| Capability | Desktop | Browser | CLI | MCP | External artifact |
|---|---|---|---|---|---|
| Project/scene CRUD | Native manager | Browser file workflow | Project commands | Shared tools | .ember/.oeg |
| Node graph | Full editor | Browser implementation verified separately | Graph commands where exposed | Graph tools where exposed | Project graph |
| Simulation | Native GPU/CPU | Browser graphics/compute limits explicit | Headless simulation/render | Shared simulation | Cache/frame data |
| Particles | Viewport/controls | Verify actual browser rendering | Export commands | Particle tools | Particle stream/geometry |
| Timeline | Timeline/curve editor | Browser parity must be proven | Key/timeline commands | Key/timeline tools | PNG/MP4/GIF/flipbook |
| Rendering/AOV | Render settings/preview | Browser preview subset | Render/export | Render tools | PNG/EXR/MP4/VDB |
| Queue/farm | UI queue/workers | Browser controls only if wired | Headless queue/farm | Queue tools | Job manifests/results |
| Blender bridge | Desktop/script | Download artifacts unless integrated | Bridge commands | Bridge tools if listed | Blender assets |
| Preferences | Native settings/keymap | Browser-specific settings | N/A | N/A | Preference file |

### Numerical, determinism and data integrity

- Trace every simulation parameter from UI/CLI/MCP through serialization to actual solver field. A visible but unwired control is not implemented.
- Record grid dimensions, cell spacing, coordinate system, timestep, substeps, domain bounds and boundary conditions in fixtures.
- CPU/GPU solvers may differ numerically; define tolerance and invariants. Never claim bitwise parity without proof.
- Fixed-seed simulations and particle spawns are reproducible within declared solver path. Cache keys include every simulation-affecting input.
- .ember/.oeg migrations preserve supported graph, parameter, animation, camera, render and history data; unknown fields do not disappear silently.
- Queue jobs are idempotent; retry/resume cannot publish incomplete or duplicate outputs as complete.
- Exporters validate dimensions, frame count, channels, AOV names, colour space, compression and VDB grid metadata.
- Project files, presets, textures, meshes, scripts, worker payloads and MCP paths are untrusted.

### Visual and audit procedure

For node/UI parity, compare interactive labels, units, defaults, ranges, enable conditions, tooltips, validation, undo behavior and saved values, not just tab names. For render parity, compare controlled scenes with matching resolution, camera, lighting, simulation state and colour management. Record external product/version/settings.

1. Add reference feature and official source/version.
2. Identify node, parameter structure, solver/render field, serialized field and automation command/tool.
3. Trace all surfaces; mark absent/unverified cells explicitly.
4. Add unit, integration, regression and round-trip tests.
5. Compare solver metrics and image/volume outputs with documented tolerances.
6. Verify desktop/browser interaction and external playback/import where claimed.
7. Update PARITY, NODES, FORMATS, MCP, ROADMAP, release notes and design audit.

The node-tab table can be Exact while wider product workflow remains Partial. Keep these claims separate.
