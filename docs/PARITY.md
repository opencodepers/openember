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
| Colour Ramp | none | Color Gradient (no tabs) | Exact | No tabs. Section renamed Color Gradient. Web v0.76.0: wired into the web volume look with the desktop maths (`colourLook`, fixture API `window.__openember.colourLook`, 3 fixture cases match Rust, rendered check proves the Render view changes and the default preset restores). Earlier v0.62.0: graph value and chain effect evaluated (`window.__openember.colourValue`). |
| Gradient Map | none | no matching Gradient Map node | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber-only post-process node with no EmberGen counterpart; it has no tabs and its rows drive the look in the renderer. Web v0.76.0: wired into the web volume look with the desktop maths (`colourLook`, fixture API `window.__openember.colourLook`, 3 fixture cases match Rust, rendered check proves the Render view changes and the default preset restores). Earlier v0.62.0: graph value and chain effect evaluated (`window.__openember.colourValue`). |
| Colour Adjust | none | no matching Colour Adjust node; Scene Colors is the closest | Closed in 0.34.0 | Closed in 0.34.0: OpenEmber-only colour node; EmberGen keeps these rows in Scene Colors, which OpenEmber also has, so no EmberGen node or tab is missing. Web v0.76.0: wired into the web volume look with the desktop maths (`colourLook`, fixture API `window.__openember.colourLook`, 3 fixture cases match Rust, rendered check proves the Render view changes and the default preset restores). Earlier v0.62.0: graph value and chain effect evaluated (`window.__openember.colourValue`). |
| Color | none | Color (no tabs) | Exact | No tabs. Row: Color, with Enabled. Web v0.76.0: wired into the web volume look with the desktop maths (`colourLook`, fixture API `window.__openember.colourLook`, 3 fixture cases match Rust, rendered check proves the Render view changes and the default preset restores). Earlier v0.62.0: graph value and chain effect evaluated (`window.__openember.colourValue`). |
| Color: Selector | none | Color Selector (no tabs) | Exact | No tabs. Rows: Position, Picked, Enabled. Web v0.76.0: wired into the web volume look with the desktop maths (`colourLook`, fixture API `window.__openember.colourLook`, 3 fixture cases match Rust, rendered check proves the Render view changes and the default preset restores). Earlier v0.62.0: graph value and chain effect evaluated (`window.__openember.colourValue`). |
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


## Web export parity (v0.61.0)

The desktop exporter writes PNG sequences, EXR sequences (32-bit float or
16-bit half-float), multi-layer EXR with every AOV pass, OpenVDB with
density/temperature/fuel/velocity fields, PNG flipbooks with a JSON sidecar,
animated GIF with a JSON sidecar, and MP4 through ffmpeg. The web exporter now
closes the three gaps below that are reachable in a headless Node test; every
row names the proof in `web/scripts/check-export-formats.mjs` (which writes
real files to a temp folder and checks their bytes) and the evidence in
`docs/measurements/v0.61.0-item3.md`.

| Export | Web before v0.61.0 | Web now | Same as desktop | Still differs |
| --- | --- | --- | --- | --- |
| Animated GIF | Not available. | `encodeGif` + Export dialog **Animated GIF**: GIF89a, one shared 256-colour median-cut palette built from every frame, no dithering, infinite loop, frame delay `clamp(floor(100 / fps), 2, 100)` cs, stepping the simulation between frames. | GIF89a header, 256-colour global table, palette method (5-bit histogram bins, median cut on the widest channel, grey-ramp padding), no dithering, loop count 0. | Desktop also writes a JSON sidecar with frame checksums and uses the shared manifest/range/resume; web downloads the GIF alone at the chosen size and frame count, and the web GIF uses this encoder rather than Rust's `gif` crate for LZW bytes. |
| EXR with all AOV passes (multi-layer) | Only the current AOV as a single RGBA layer. | `encodeExrLayers` + Export dialog **OpenEXR with all AOV passes**: one scanline, no-compression EXR with `<layer>.A/B/G/R` FLOAT channels sorted by channel name for the web-drawable passes; v0.70.0 item 5 adds `pressure` and `six-point` so the layer list is 13 passes in desktop order (`beauty`, `emission`, `density`, `temperature`, `velocity`, `motion-vector`, `depth`, `normal`, `shadow`, `scattering`, `fuel`, `pressure`, `six-point`). | Channel naming and grouping, A/B/G/R order, float32 pixel type, sorted channels, no compression, scanline offsets and dataWindow layout (`crates/openember-io/src/export/exr/layers.rs`). | Desktop can export a whole frame range to a folder with manifest/resume, while web writes one frame at a time; web values are linearised from the rendered 8-bit sRGB pixels, like the existing single-frame EXR; WebGL 1 cannot draw Pressure/Six Point and falls back to Render. |
| Half-float single-frame EXR | Single-frame EXR was 32-bit float only (half-float existed only in the shared sequence exporter). | `encodeExrRgba(..., { bitDepth: 16 })` + **Float 32-bit / Half-float 16-bit** picker on OpenEXR frame: A/B/G/R HALF channels (pixel type 1), round-to-nearest-even `toHalf`, half the bytes of float32. | Single-part scanline EXR, channel order A/B/G/R, pixel type 1 for 16-bit, no compression, dataWindow/displayWindow, half conversion rounding ties to even (`exr/mod.rs` `encode_half` / `to_half`). | Still one frame of the current AOV only; no frame sequence, folder picker, resume or manifest from this control (use Frame sequence for those); values are linearised from 8-bit sRGB pixels, not scene-linear HDR; no zip-like layer options. |
| Multi-frame particle range (JSON/CSV) | Current frame only as one JSON or CSV download. | Export dialog **Particle stream** range controls: first frame, last frame, frame step, base name, one file per frame (`<name>.<frame>.<ext>`) or one combined file, spawn frame per particle, format JSON/CSV, stream full/points, resume and folder/ZIP export. Writes a `<name>.manifest.json` from the shared Rust `ParticleManifest` type through the WASM bridge; resume keeps only files whose manifest settings, frame, byte size and FNV-1a 64 checksum still match. Real-file test in `web/scripts/check-export-formats.mjs` (frames 2,4,6 at step 2; JSON file bytes 73613+73609+73606; combined CSV 78245 bytes, 1440 rows) and desktop pin test `particle_manifest_and_resume_format_are_pinned` in `crates/openember-app/src/particle_export.rs`. | Frame list (`start..=end` by `step`, reversed range walked from the lower value, step 0 acts as 1), `rows_for_frame` row stream, `<name>.<frame>.<ext>` / `<name>.<ext>` naming, manifest fields and order, FNV-1a 64 file checksums, resume rule, JSON and CSV text (`crates/openember-io/src/export/particle.rs`, `crates/openember-graph/src/particle_stream.rs`). | v0.70.0 item 3 drives the Export dialog controls from the saved Export: Particles node (and writes every edit back, including `spawn_range`), and writes to a chosen folder or a ZIP download; v0.63.0 ZIP resume (`buildParticleRangeZip`/`particleZipResumePlan`/`readZip`, `exportParticlesRangeZip({ previousZip })`) puts the manifest first and reuses matching frames from a previous ZIP (real-file test deleted `spark.4.json`: 2 reused, 1 encoded, ZIP 221,981 bytes, manifest `resumed: 2`); v0.64.0 stores the last ZIP in IndexedDB (`web/src/particle-zip-store.js`), offers it after reload with its manifest fields and Use/Forget saved ZIP controls, and a reload probe reused all 3 frames (221,981-byte ZIP, manifest `resumed: 3`) while IndexedDB-unavailable still writes a fresh ZIP. v0.68.0 drives the folder picker path in a real Chromium check for GIF folder, GIF resume and multi-layer EXR folder exports through real OPFS directory handles (`docs/measurements/v0.68.0-item6.md`); v0.69.0 item 6 extends that check to the particle-range folder button (5 `readwrite` OPFS calls, resume 3, `docs/measurements/v0.69.0-item6.md`); the OS dialog itself remains an owner eye-check. Desktop writes relative to `assets/exports` or its absolute node filename. |

Still different after v0.66.0 (honest open web export gaps):

- MP4 through ffmpeg is desktop only. v0.69.0 item 5 adds a documented
  refusal in the web Export dialog: the **MP4 video (ffmpeg)** row has a
  disabled button and says the page has no MP4 encoder, and gives the exact
  route (Desktop → Render queue with ffmpeg, or Frame sequence → PNG →
  sequence ZIP and `ffmpeg -framerate <fps from manifest.json> -start_number
  <first frame> -i <name>_%04d.png -c:v libx264 -pix_fmt yuv420p out.mp4`).
  `window.__openember.mp4Refusal()` reports `available: false` and
  `exportMp4()` throws the same message. The viewport clip records WebM in
  CI Chromium and writes MP4 only when the browser's MediaRecorder supports
  `video/mp4`; its playback is not checked and it is not a frame-range
  export (`docs/measurements/v0.69.0-item5.md`).
- OpenVDB from the browser (closed in v0.66.0 item 4): the browser now selects
  density/temperature plus optional fuel and velocity grids and none/zip/blosc
  compression through the shared Rust `encode_vdb_with_fields_transform`
  encoder; one wasm-safe OpenVDB-rs UUID path is vendored so the browser does
  not trap on the missing wasm32 system clock. v0.69.0 item 2 adds a **384 MiB
  (402,653,184 bytes)** dense source-memory budget checked before dense
  allocation, refusing hostile 512³ headers with grid names, voxels,
  compression, bytes and limit in the message (fixtures 318,865 and 44,600
  bytes; peak heap deltas 865 and 1,592 bytes; wasm memory +0 bytes;
  `docs/measurements/v0.69.0-item2.md`).
- Particle range export is now driven by the saved Export: Particles node
  (closed in v0.70.0 item 3): the dialog initializes every particle control
  from the node and writes edits back, adds First/Last spawn frame controls
  for `spawn_range`, and passes the range through `oe_particles_export_range`
  to the shared desktop `rows_for_frame` bridge (old bridge keeps the 0..60
  default). Browser checks pinned node write-back, reopen control values and a
  real folder-picker export of 3 JSON files plus manifest (64,837 + 73,616 +
  73,613 bytes) with resume 3. ZIP downloads resume from a previous ZIP
  (manifest first, matching frames reused; STORE archives only; same-session
  cache, explicit `previousZip`, or the last ZIP kept in IndexedDB and offered
  after reload with Use/Forget controls; IndexedDB unavailable falls back to a
  fresh download with a status note). The real native folder picker path is
  driven for GIF, multi-layer EXR and particle-range folder exports (real OPFS
  handles; particle range uses 5 `readwrite` calls and resumes 3 files); the
  OS dialog itself and a persisted-file picker for a ZIP from another machine
  remain open. `docs/measurements/v0.70.0-item3.md`.
- The browser writes a chosen folder/range with manifest and resume through
  the shared frame sequence exporter (PNG/half-float/float EXR), the particle
  range exporter (`exportParticlesRangeFolder`), and v0.66.0 item 4 GIF and
  multi-layer EXR folder actions (`exportGifFolder`, `exportExrLayersFolder`):
  selected range, step, naming, shared `<name>.manifest.json`, reusing only
  matching files whose manifest settings, byte size and checksum still match.
  The single-download GIF and layer EXR buttons remain. The folder picker
  path is driven in a real browser check for GIF, layer EXR and particle
  range (v0.68.0 item 6 and v0.69.0 item 6, real OPFS directory handles); the
  OS native dialog itself and its look still need an owner eye-check.
- The two extra desktop AOVs (`pressure`, `six-point`) are now drawable on
  WebGL 2 (closed in v0.70.0 item 5): Pressure packs the CPU last-projection
  pressure into velocity alpha; Six Point probes six density points; both sit
  after Fuel in desktop pass order (13 passes) and reach the picker, PNG,
  flipbook, EXR and multi-layer EXR (`pressure.A/B/G/R`, `six-point.A/B/G/R`).
  Limits: web Six Point uses the six-probe RGB split with web albedo/light
  direction; WebGL 1 falls back to Render for extra AOVs. v0.71.0 item 5a
  closes the multi-domain zero pressure limit: `oe_pack` packs the composite
  or picked-domain pressure with its peak scale, desktop data passes use the
  matching domain pressure, and Boxes packs zero (`docs/measurements/v0.71.0-item5a.md`).
  `docs/measurements/v0.70.0-item5.md`.

v0.68.0 (1 January 2027, after the already tagged v0.67.0): the browser check
now drives the folder picker path for GIF folder, GIF resume and multi-layer
EXR folder exports through real OPFS directory handles
(`docs/measurements/v0.68.0-item6.md`); the OS native dialog itself remains an
owner eye-check. Items 3–5 of the round were already shipped in v0.66.0
(item 4 #114, item 5 #115, item 3 #113/#117); no redo. Item 2 gained the force
probe in #119. Release housekeeping (v0.66.0 tag, v0.61.0–v0.63.0 assets,
branch cleanup) is in `docs/measurements/v0.68.0-item1.md`.

v0.70.0 (1 January 2027, after the tagged v0.69.0): the `domain view picker`
web check flake was fixed at its cause in `drawNow` (dirty flag cleared before
the async upload and restored on error; no threshold changed; Boxes 128 -> 0
bright pixels, mean 18.6 -> 12.28; Composite 462/56.69, Main 411/51.83,
Embers 445/52.87). The browser Export dialog now opens from and writes back to
the saved Export: Particles node with `spawn_range` controls
(`docs/measurements/v0.70.0-item3.md`); imported OBJ meshes are drawn in the
web viewport through the render worker and WebGL 1/2 with desktop placement
and Rendering rows (`docs/measurements/v0.70.0-item4.md`); WebGL 2 draws
Pressure and Six Point AOVs in desktop pass order (13 passes) and they reach
PNG/flipbook/EXR/multi-layer EXR (`docs/measurements/v0.70.0-item5.md`); web
volume-light shadow taps follow Self-shadow steps (0 disables, clamp 0..16,
max(taps,2); `docs/measurements/v0.70.0-item6.md`); and the active wired
volume processing chain runs on a copy of the viewport fields before upload up
to 64³ (`docs/measurements/v0.70.0-item7.md`). Open web limits recorded below:
the volume pass is synchronous on the page thread and skipped above 64³;
Blend/Volume Blend use the original solver volume as second operand; there is
no age channel; Volume Blur runs once per field cell; Volume Remap pressure
source returns 0 and velocity is not transformed; multi-domain pressure packs
zero; WebGL 1 falls back to Render for extra AOVs; mesh bytes are runtime-only;
Six Point uses the web six-probe split. No hardware GPU, display, Houdini,
Safari, Firefox or phone check was made. Tag `v0.70.0` is on the PR #141 merge
commit `481decade` (release id 506440581, 9 assets, notes 10038 chars); see
`docs/measurements/v0.71.0-item1.md`. Measurements:
`docs/measurements/v0.70.0-item{1..8}.md`.

v0.71.0 (1 January 2027, after the tagged v0.70.0): the active volume
processing chain now runs in the existing solver Web Worker (`volume-chain`
command; synchronous main-thread path remains only for `?worker=0` or
browsers without workers) and the 64³ skip stays because the measured 64³
Blur+Remap pass is 723.5 ms in Node V8 and 707.3 ms main vs 724 ms worker in
Chromium; the two captures are identical (sha256 ce8fb12c…, probe hash
3207822757, mean 42.53) and the page timer gap drops 792.2 ms -> 7.4 ms
(`docs/measurements/v0.71.0-item2.md`); web Volume Remap reads the live
pressure grid for `ModSource::Vorticity` (code 6) from packed velocity alpha
(density fixture 0.5 -> 0.75; browser mean on 43.64 vs off 44.38; WebGL 1
stays 0; `docs/measurements/v0.71.0-item3.md`); Blend and Volume Blend use
the processed volume at the Blend step as the second operand (density
0.196875 -> 0.18140625, temperature 0.342 -> 0.3024; with one web solver
volume Mix and Max self-blend return the first operand unchanged, stated in
the node note and workbench row; `docs/measurements/v0.71.0-item4.md`);
multi-domain pressure is packed for the composite and picked domains on web
and used by desktop data passes (core peaks Main 0.088070 / Embers 0.031771 /
composite 0.111495; packed composite 0.118364 / Main 0.089823 / Embers
0.029245 / Boxes 0; browser Pressure AOV means Composite 16.17, Main 14.39,
Embers 14.77, Boxes 10.71 with 0 bright pixels; `docs/measurements/v0.71.0-item5a.md`);
and the generic Modulator Constant/Oscillator kinds and Source remap are
evaluated in the browser with desktop-pinned fixtures (Constant 250 -> 100,
2.75 -> 2.75, -5 -> -2; remapped strength 4 -> 0.16, missing source 0;
`docs/measurements/v0.71.0-item5b.md`). Remaining web limits: volume chain
skipped above 64³, no age channel, Volume Blur per field cell, velocity is not
transformed, WebGL 1 extra AOV fallback, Six Point uses the web six-probe
split, mesh bytes runtime-only, generic Modulator MIDI import file bytes stay
runtime-only. No hardware GPU, display, Houdini, Safari, Firefox or phone
check was made. Measurements: `docs/measurements/v0.71.0-item{1..6}.md`.

v0.73.0 (2 January 2027, after the tagged v0.72.0): tag `v0.72.0` release
507064529 verified (9 assets, SHA256SUMS OK, notes match) and versions bumped
to 0.73.0 / 0.73.0-web.1. The web Render view flame loss is fixed at the root
(negative-base `pow` in the blue emission band replaced by a direct square in
all four shaders; 48³ before/after stills; 10-preset above-background gate and
source guard; `docs/measurements/v0.73.0-item2.md`). Web Volume Processing
stays capped at 64³ with the measured reason and a new visible viewport
notice; WebGL 1 extra-AOV Render fallback is explicit and checked for all nine
extra passes (`v0.73.0-item3.md`). Web Six Point draws on the desktop opaque
black background and runtime mesh bytes are reported with real 512²/1024² grid
costs (`v0.73.0-item4.md`). Remaining web limits: volume pass capped at 64³
with notice, mesh/MIDI import bytes runtime-only, Six Point uses web
albedo/light direction, desktop GPU solver parity and hardware/OS checks.
Measurements: `docs/measurements/v0.73.0-item{1..4}.md`.

v0.74.0 (2 January 2027, after the tagged v0.73.0): README badge fixed to
v0.73.0 and versions bumped to 0.74.0 / 0.74.0-web.1. WebGL 1 now draws
Pressure (mode 12) and Six Point (mode 13) natively using signed pressure in
the velocity atlas alpha and the same six density probes, with the WebGL 2
direct-clamp output (no gamma/bg blend; Six Point opaque black) fixed after
review; the other seven extra AOVs still fall back to Render with a notice
(`docs/measurements/v0.74.0-item2a.md`). Web Volume Processing was measured in
the solver worker at 72³/96³/128³ (pass 1,053 / 2,622 / 6,022.2 ms; frame
2,562.8 / 6,111.3 / 14,480.2 ms vs 64³ 756.9 / 2,021.1 ms); the default 64³
skip stays with the measured reason and a notice naming the 128³ cost
(`v0.74.0-item2b.md`). Desktop GPU solver parity now has a same-fixture test on
32³, 20 steps comparing GpuSolver with the CPU reference: llvmpipe software
Vulkan 2 passed; worst temperature max abs 8.46e-6 (relative L2 1.44e-7),
density 4.17e-7, fuel 9.31e-9, pressure 4.77e-7; differences are f32 ordering
on this fixture only, no hardware GPU, and emitter/burner injection, forces,
colliders, masks, multi-domain, render textures and age are not in the fixture
(`v0.74.0-item2c.md`). The OS native folder dialog was not driven: desktop
uses the in-app egui path dialog (2 tests), and the real web
showDirectoryPicker rejects in headless Chromium with AbortError because the
VM has no display, D-Bus or portal/Xvfb/GTK binaries (`v0.74.0-item2d.md`).
The smoke-moving-into-an-empty-cell age regression test was added (density
1.000000, age 2.100000 s; old density probe 0.000000 s); the root fix was
already in PR #154 (`v0.74.0-item2e.md`). Remaining web limits: volume pass
capped at 64³ with notice, WebGL 1 extra AOVs other than Pressure/Six Point
fall back to Render and Pressure/Six Point use 8-bit atlas quantization,
mesh/MIDI import bytes runtime-only, Six Point uses web albedo/light direction;
OS native folder dialog owner eye-check; hardware GPU/display/Houdini/Safari/
Firefox/phone checks.

v0.76.0 (2 January 2027, after the tagged v0.75.0): colour nodes Colour
Ramp, Gradient Map, Colour Adjust, Color and Color Selector now feed the web
Render look with desktop maths and 3 Rust/web fixture cases each plus a
rendered check (`v0.76.0-item2.md`); the bit-exact web CPU volume chain is
64³ 839.40 -> 52.03 ms and 72³ 1216.26 -> 70.71 ms with identical density and
temperature hashes, so the cap moved to 72³ (`v0.76.0-item3.md`); WebGL 1
8-bit atlas error measured on a fixed frame is Beauty 200/255 (78.4%),
Pressure 16/255 (6.3%), Six Point 25/255 (9.8%), atlas kept 8-bit and error
in the AOV note (`v0.76.0-item4.md`); WebGL 1 draws all 13 AOVs natively and
OpenVDB Age grid exists desktop and web (`v0.76.0-item5.md`). Remaining web
limits: volume cap 72³ (96³+ skipped), WebGL 1 8-bit atlas precision and
key-light-only Scattering, hardware/display/Houdini/Safari/Firefox/phone
checks, native OS folder dialog owner eye-check.

v0.76.0 item 5 (2 January 2027): WebGL 1 now draws all thirteen desktop AOV
passes natively (Emission, Depth, Fuel, Normal, Motion Vector, Shadow and
Scattering added to Pressure and Six Point) from the 8-bit field atlases;
there are no Render fallback AOVs, the note says so and check-web asserts all
twelve extra passes on WebGL 1 (`docs/measurements/v0.76.0-item5.md`). The
OpenVDB Age grid is written and read desktop and web: `VdbField::Age` sits
after Fuel, the default VDB field list is density/temperature/fuel/age/
velocity, the web export has an Age checkbox (bit 16) and check-web expects
five grids including `age`. Remaining WebGL 1 limits: 8-bit atlas precision
(measured in v0.76.0 item 4), Scattering key-light shadow only, hardware
checks.

v0.75.0 (2 January 2027, after the tagged v0.74.0): triage merged PR #167
green and fixed the README badge to v0.74.0 with versions 0.75.0 /
0.75.0-web.1. WebGL 1 keeps the Render fallback for exactly Emission, Motion
Vector, Depth, Normal, Shadow, Scattering and Fuel; the note, select title,
workbench card and `aovFallback()` now name all seven and check-web asserts
the list (`docs/measurements/v0.75.0-item2a.md`). Web volume fast paths at
72³ (half-density 215.3 ms, separable 300.3 ms, one-pass 138.3 ms vs 64³
reference 225.8 ms) all change the density sum against full 72³
(231,024.5314), so none is enabled and the 64³ cap stays; solver-only options
recorded (`v0.75.0-item2b.md`). Desktop and web Mesh Import, Import and MIDI
Import panels report parsed source bytes and retained runtime bytes (36
B/triangle; 16 B/note + track-name bytes): 512² mesh 16,594,040 parsed /
18,800,712 runtime B, 1024² 68,743,436 / 75,350,088 B, real MIDI 547 / 1,029
B (`v0.75.0-item2c.md`). Web Six Point now uses the desktop key direction,
scatter albedo/shade colour, anisotropy phase and scatter tint; Rust fixture
and check-web compare number to number (`v0.75.0-item2d.md`). Desktop in-app
path dialog shows the full path, remembers the last folder per project and
refuses a missing folder with a clear message (3 tests); native OS dialog
stays an owner check (`v0.75.0-item2e.md`). Remaining web limits: volume
pass capped at 64³ with notice, WebGL 1 fallback for seven AOVs and 8-bit
quantization for native passes, OS native folder dialog and hardware/display
checks.

v0.72.0 (1 January 2027, after the tagged v0.71.0): the v0.71.0 release was
verified (tag `8e763453`, release id 506614951, 9 assets) and versions bumped
to 0.72.0 / 0.72.0-web.1. The 72³/96³ volume processing pass was measured in
the solver worker (64³ reference hash 3207822757 mean 42.53; 72³ pass
722.1 ms, renderNow 1.96 s; 96³ pass 1,646.8 ms, renderNow 3.90 s); the
default 64³ limit stays because the measurement does not support lifting it
(`docs/measurements/v0.72.0-item2.md`). A second Simulation node now runs a
second live wasm engine and provides web Blend its second operand (32³
factor 0/0.5/1 means 39.04/38.95/38.97, hashes 3194612087/3568735776/
3879605756; `?worker=0` factor 0.5 matches the worker) keeping one-solver
self-blend cases unchanged (`v0.72.0-item3.md`). Desktop and web now transform
velocity sampling with Volume Transform (`vx` along Z 3,2,1,0, raw pressure
alpha kept) and apply MeshShape rotation in sampling, mesh gizmo, panels,
web schema/overlay and collider voxelisation (overlay hash 1867030259 ->
148023623, mean 49.44 -> 48.86; `v0.72.0-item4.md`). Smoke age is carried in
the CPU/WASM solver, volume chain, WebGL 1/2 renderer and smoke-age ramp
(10/20 frames ageMax 0.1279 -> 0.2827 s; target-all Remap scales ageMax to
0.5654 and densitySum 140.69 -> 281.37; `v0.72.0-item5.md`). Remaining web
limits: volume pass skipped above 64³ by default, Volume Blur per field cell,
WebGL 1 extra AOV fallback, Six Point uses the web six-probe split, mesh bytes
runtime-only, generic Modulator MIDI import file bytes runtime-only,
multi-domain composite fuel 0 and single-grid age packing. No hardware GPU,
display, Houdini, Safari, Firefox or phone check was made. Measurements:
`docs/measurements/v0.72.0-item{1..5}.md`.

v0.69.0 (1 January 2027): browser VDB source-memory budget (384 MiB before
allocation); per-domain VDB/mesh import seeding with saved `seed_domain`
(VDB seed density sum 256.0; twin-domain mesh seed [278.45, 38.40]);
camera/MIDI import local file loading with validation, clear refusals and
shown values (runtime-only, reopened projects ask again); MP4 documented
refusal with exact ffmpeg guidance; the eight Volume node kinds evaluated in
the web graph (the viewport still does not run the volume passes); all five
desktop light node kinds in the web light list with Ambient listed with its
skipped reason (6 lights -> 4 packed, 1 limit, 1 ambient skipped); and the
particle-range folder picker driven in Chromium through **5** `readwrite`
OPFS calls with resume 3. The `domain view picker` web check flaked again in
this round and was rerun green without changing thresholds. Measurements:
`docs/measurements/v0.69.0-item{1..8}.md`.

## Web node parity: evaluated kinds (v0.61.0)

The web graph lists all 50 desktop node kinds with the desktop parameter names
and defaults (`web/src/node-schemas.js`, `web/scripts/check-node-schemas.mjs`:
41 schemas plus 9 handled kinds, 50 menu entries, 544 fields after the item 3 import transform rows). The browser
compiles the five shape/volume-mask kinds in the solver. In v0.61.0 the
browser also evaluates two more desktop node kinds with the same maths and the
same parameter names, in `web/src/node-math.js`, and shows the value on the
node card and in the node panel:

| Web node kind | Desktop source | Parameter names | Web maths | Fixed-input proof |
| --- | --- | --- | --- | --- |
| Modulator: Constant (`mod_constant`) | `NodeKind::ModConstant`, `ModulatorParams::value`, `crates/openember-graph/src/params/modulator.rs` | `value`, `range_min`, `range_max`, `amount`, `offset` | `constantModulatorValue`: raw `value` clamped to `min(range_min, range_max)..max(range_min, range_max)`, the same clamp as desktop `modulator_value` when no source input is set. | `crates/openember-graph/tests/v061_web_node_math.rs` and `web/scripts/check-node-kinds.mjs`: 2.75 -> 2.75 at frames 0 and 42; 250 -> 100; -5 with range -2..3 -> -2. |
| Oscillator (`oscillator`) | `NodeKind::Oscillator`, `OscillatorParams::value`, `wave`, `deterministic_noise` | `shape`, `rate`, `amplitude`, `phase`, `offset` | `oscillatorValue`: `offset + wave(shape, seconds * rate + phase) * amplitude`, with seconds = frame / fps and the six desktop waves including the 64-bit deterministic noise hash. | Same two tests: triangle, rate 2.5, amplitude 3, phase 0.1, offset 0.25 at frame 18, 60 fps -> 1.45; sine, rate 0.5, amplitude 2, phase 0, offset 0.5 at frame 15, 60 fps -> 1.91421356; wave fixtures sine 0.125 -> 0.70710677, triangle 0.125 -> 0.5, saw 0.125 -> -0.75, square 0.125 -> 1, square 0.875 -> -1, constant 0.37 -> 1, noise cycle 3 -> 0.72539854. |
| Generic Modulator, Math mode (`modulator` with `kind="math"`) | `ModulatorKind::Math`, `MathOp::apply`, `crates/openember-graph/src/params/modulator.rs` | `kind="math"`, `operation`, `value`, `range_min`, `range_max`; two sorted wired Modulator inputs | `mathOpApply` plus sorted input reading (fallback `value` for a missing input) and the desktop final range clamp; inputs are the unique wired Modulator node ids sorted by id. | `crates/openember-graph/tests/v062_web_node_math.rs` and `web/scripts/check-node-kinds.mjs`: inputs 6 and 4 give add 10, subtract 2, multiply 24, divide 1.5, min 4, max 6, power 1296 (range -2000..2000); one input 6 with fallback value 1 gives add 7. |
| Modulator: Combine (`mod_combine`; generic Modulator with `kind="combine"` uses the same maths) | `ModulatorKind::Combine`, `BlendKind`, `modulator.rs` | `kind="combine"`, `blend`, `weight`, `value`, `range_min`, `range_max`; two sorted wired Modulator inputs | `blendApply`: mix `a + (b - a) * clamp(weight,0,1)`, add `a + b * weight`, multiply `a * b`, max `max(a,b)`, sorted inputs with fallback `value`. | Same two tests: inputs 2 and 10 give mix weight 0.25 -> 4, add weight 0.5 -> 7, multiply -> 20, max -> 10. |
| Generic Modulator, Time shift mode (`modulator` with `kind="time_shift"`) | `ModulatorKind::TimeShift`, `modulator.rs` | `kind="time_shift"`, `offset`, `value`, `range_min`, `range_max`; first sorted wired Modulator input | `valueDepth(child, frame - offset, fps)` recursively; with no wired input gives `value`, then the final range clamp. | Same two tests: sine oscillator (rate 1, amplitude 2, offset 1) at frame 30, 60 fps shifted back 12 frames -> frame 18 -> 2.902113; time shift with no input and value 1 -> 1. |
| Mesh Import (`mesh_import`) | `NodeKind::MeshImport`, `MeshFlowParams::frame_at` / `frame_path`, `crates/openember-graph/src/params/import.rs` | `animation_frames`, `first_frame`, `frame_padding`, `animation_fps`, `playback_enabled`, `playback_rate`, `playback_mode`, `playback_offset`, `mesh.path` | `meshImportFrameAt` / `meshImportFramePath`: same loop/once/ping-pong, fps fallback 24, absolute rate and offset and `{frame}` token or padded suffix; selected frame and path shown on the node card/panel and returned by `window.__openember.nodeValue`. Saved parameters only; no local OBJ read. | `crates/openember-graph/tests/v066_web_import_math.rs` and `web/scripts/check-node-kinds.mjs`: 4 frames at 24 fps -> 0 at 0 s, 2 at 0.1 s, loop 0 at 0.5 s, once 3, ping-pong 2 at 0.2 s and 0 at 0.25 s; rate 2 offset 0.05 -> 0 at 0.05 s and 2 at 0.15 s; paused -> 0; `pulse.obj` -> `pulse_0000.obj`/`pulse_0003.obj`; `frame_{frame}.obj` first_frame 10 index 2 -> `frame_0012.obj`. |
| VDB Import (`vdb_import`) | `NodeKind::VdbImport`, `VdbImportParams::frame_at` / `frame_path` / `path_at` / `sequence_count`, `import.rs` | `path`, `sequence`, `first_frame`, `last_frame`, `frame_padding`, `playback` | `vdbImportSequenceCount` / `vdbImportFrameAt` / `vdbImportFramePath` / `vdbImportPathAt`: same absolute frame timing, loop/once/ping-pong and padded path replacement; card/panel shows the selected frame and path. Saved parameters only; this evaluator does not read VDB file bytes. | Same Rust test and JS check: sequence 2..4 has 3 files; timeline 3 -> frame 3 `fireball_0003.vdb`; before start holds 2; loop 5 -> 2 and 7 -> 4; once 1 -> 2 and 9 -> 4; once 0..2 -> 0,1,2,2; ping-pong 0..6 -> 0,1,2,1,0,1,2; token path frame 12 -> `fireball_0012.vdb`; `plume.vdb` -> `plume_0012.vdb`; non-sequence stays `plume.vdb`. |
| Import (`import`) | `NodeKind::Import`, `ImportParams` (mesh flow + nested `volume`), `import.rs` | flattened mesh playback fields, `mesh.path`, `volume.*`, `use_mesh`, `use_volume` | `importNodeValue`: evaluates the mesh and volume halves together at the timeline frame (same functions above) and reports each half's `active` flag; card/panel and `nodeValue` show both. Saved parameters only; no local OBJ or VDB or camera/MIDI file read. | Same Rust test and JS check: frame 3 at 24 fps gives mesh `pulse_0003.obj` (frame 3) and volume `fireball_0003.vdb` (frame 3). |

Limits and kinds deliberately left out this round:

- `mod_constant` and `oscillator` evaluate their value only; the browser does
  not wire the value into another node's parameter (desktop `WriteTarget` /
  `ParamTarget` modulation is not implemented in the web graph), and the
  desktop `Source remap` input (a parameter read from another node) is edited
  and saved but not applied in the browser. The node panel says so.
- In v0.62.0 the browser evaluates the generic `modulator` Math and Time
  shift modes and `mod_combine` with the desktop maths; the generic Modulator
  Oscillator, Cycle and ADSR modes and `mod_cycle`/`mod_adsr` still edit and
  save only (panel note unchanged).
- Modulator parameter wiring (v0.62.0): the browser node inspector for
  `oscillator`, `modulator`, `mod_constant`, `mod_cycle`, `mod_combine` and
  `mod_adsr` has an Output section with **Target node** and **Target parameter**
  pickers. It stores desktop `ParamTarget` objects (`target` on Oscillator,
  `target_param` on modulators) with desktop numeric field names such as
  `strength`, `fuel` or `gravity.1`. `genericWrites` / `applyGenericWrites` in
  `web/src/node-math.js` port desktop `generic_writes` / `apply_generic`; the
  panel shows the evaluated write at the current frame and
  `window.__openember.modulatorWrites` returns it. Worked example
  (`crates/openember-graph/tests/v062_modulator_wiring.rs` and
  `web/scripts/check-node-kinds.mjs`): sine oscillator rate 1 amplitude 2
  targeting emitter `fuel` gives 2.0 at frame 15; constant 3 targeting force
  `strength` gives 3.0; applying both sets force `strength` 3.0 and emitter
  `fuel` 2.0 and a repeated frame is stable. v0.63.0 live solver feed: the Rust
  web engine `Engine::step_once` compiles a per-frame runtime graph copy with
  `apply_modulation` at the project timeline `fps`
  (`document.timeline.fps` in v0.64.0; it was fixed 60 fps in v0.63.0), so
  writes reach real solver parameters (`emitter.fuel`, `emitter.temperature`,
  `force.strength`) each step without mutating the stored project. Desktop-pinned tests:
  `crates/openember-graph/tests/v063_modulator_live.rs` (1 passed: compiled
  fuel 0.25 -> 2.0, force strength 0.5 -> 3.0, stored graph unchanged) and
  `openember-web` 11 passed (fuel/strength 0 -> 2.0/3.0, density > 0 after 8
  steps, stored values 0). Chromium probe: constant 3 -> 0.2 and oscillator
  amplitude 2 -> 6 changed `solverProject()` fuel 3 -> 0.2 and temperature
  2 -> 6; 12-step density sum 372.28 -> 276.28, temperature sum 1015.12 ->
  1159.28; stored project stayed 0.75/2.4. v0.64.0 closes the review limits:
  engine tests assert `engine.project`, the JS probe helper rejects
  non-integer writes to integer targets, node notes separate display from live
  Rust evaluation, runtime collider geometry is voxelised each modulated step
  and runtime domain configurations feed `step_domains()` and survive
  view-only rebuilds via a runtime cache; the JS typed probe covers shape,
  remap, camera look-at, modulator cycle and recursive clip/blend integer
  paths. Closed in v0.65.0 (#108): particle sprite flight reads the
  runtime-compiled emitters, forces and colliders; v0.68.0 adds the
  force-strength before/after probe (#119,
  `docs/measurements/v0.68.0-item2.md`); no legacy `WriteTarget` picker is
  exposed in the browser.
  Measurements and commands: `docs/measurements/v0.63.0-item1.md` and
  `docs/measurements/v0.64.0-item1.md`.
- Colour graph kinds (v0.62.0): the browser evaluates all five reachable kinds
  with the desktop maths from `params/colour.rs` and `colour_map.rs`, using
  desktop JSON field names. `web/src/node-math.js` has `colourRampOrdered`,
  `colourRampSample`, `colourRampPacked`, `colourRampSourceCode`,
  `colourSelectorSample`, `colourAdjustApply`, `turnHue`, `colourChain` and
  `colourLook` (a pure `LookSettings` port: ramp packing, gradient map gain and
  invert, adjust on ramp and background, flat colour on/off, selector fixed
  ramp or wired Colour Ramp gradient). The inspector shows the evaluated value
  and `window.__openember.colourValue(nodeId)` returns it. Cross-check
  fixtures are pinned in `crates/openember-app/src/colour_map.rs`
  (`v062_colour_fixtures_match_the_web_check`) and
  `web/scripts/check-node-kinds.mjs`: ramp samples 0.25 = [0.5, 0.25, 0.5],
  0.75 = [0.9, 0.55, 0.2]; selector fixed 0.5 = [0.9142857, 0.3457143, 0.08],
  wired ramp 0.25 = [0.5, 0.25, 0.5]; adjust saturation 0 gives luma
  [0.53662, 0.53662, 0.53662], hue 90 gives [0.9, 0.3943, 0.8728]; chain ramp
  -> adjust -> map strength 0.5 ends at grey [0.31404, 0.31404, 0.31404].
  v0.63.0 viewport feed: `lookFromRender()` runs `colourLook` when a colour
  node is wired into the Render Colour pin; without one the plain Render look
  is the fallback (`colourGraph.changed` false, bgTop [0.1,0.13,0.17],
  bgBottom [0.03,0.04,0.055], shade off). Wired results map `background_top`/
  `background_bottom` and `shade_colour`/`shade_colour_on` to shader uniforms
  (`uShadeColour`/`uShadeOn` on WebGL 2 and WebGL 1) and expose the full result
  as `look.colourGraph`. Chromium probe: editing saved ramp stops to red/blue
  changed `look.colourGraph.ramp` to `[[0,1,0,0],[333.3333,0.6667,0,0.3333],
  [666.6667,0.3333,0,0.6667],[1000,0,0,1]]`; `renderNow()` ran WebGL 2 worker
  with no page errors (first frame 458.7 ms); 68 web node-kind checks passed.
  v0.64.0 flame pixels: when a colour graph is wired into Render Colour, the
  evaluated ramp drives flame colour in the web shader, and the
  gas-temperature blackbody curve remains the fallback when nothing is wired.
  Before/after 1440x900 stills, flame-region pixel probe and desktop
  cross-check fixtures are in `docs/measurements/v0.64.0-item2.md`. v0.64.0
  review follow-up: ramp `strength` 0 (or negative) leaves the prior look
  unchanged on web and desktop, missing strength defaults to 1, positive
  strength is treated as 1 and does not scale the ramp; `age_field` source 4
  uses scale 1000 and inverted temperature ramps reflect about 1220 (other
  sources 1000). Limits: the `OPENEMBER_AGE` environment override is not
  applied; colour-chain links are followed by `colour` pin input only, and no
  colour editor UI beyond the existing node rows is added.
  `docs/measurements/v0.63.0-item2.md`.
- Import kinds (v0.66.0 item 5):
  - `mesh_import`, `vdb_import` and `import` evaluate saved playback state in
    the live web graph (selected sequence frame, file path and active flags).
    v0.69.0 item 3 adds browser **Import OBJ** and per-domain VDB/OBJ seeding:
    the Export dialog reads the chosen file and seeds the owning domain's grid
    (surface samples for OBJ, resampled VDB grid for VDB) selected by the
    saved `seed_domain` (0 = first, 1 = second). Playback evaluation still does not read sequence file bytes. v0.70.0 item 4
    parses imported OBJ bytes, keeps the triangles for the session and draws
    them in the web viewport through the render worker and WebGL 1/2 with the
    desktop offset/centre/scale placement and Rendering rows (`show_in_viewport`,
    `shaded`, `wireframe`, `mesh_color`, `opacity`); limits: no mesh rotation
    (desktop `MeshShape` has no rotation field), mesh bytes are runtime-only,
    4000 wireframe segments and 6000 fill triangles, and full mesh flow/solver
    injection stays desktop work. See `docs/measurements/v0.70.0-item4.md`.
  - `camera_import` (closed for file loading in v0.69.0 item 4): the node panel
    now loads a local camera JSON file in the browser, validates position,
    target and field of view, shows the values and applies the pose; loaded
    `position`, `target` and `field_of_view` stay runtime-only like desktop's
    `#[serde(skip)]` fields, and reopening the project asks for the file
    again. `docs/measurements/v0.69.0-item4.md`.
  - `midi_import` (closed for file loading in v0.69.0 item 4): the node panel
    now loads a local `.mid` or JSON note file in the browser, validates it,
    shows tempo, track names, note count and first notes, and refuses bad
    files with a clear message; `tempo`, `tracks` and `notes` stay
    runtime-only and reopening asks for the file again.
    `docs/measurements/v0.69.0-item4.md`.
  - Volume processing kinds (v0.69.0 item 6): the eight `blur`, `remap`,
    `transform`, `blend`, `volume_blur`, `volume_remap`, `volume_transform`
    and `volume_blend` nodes now evaluate their desktop plan in the web graph
    (`volumeNodeValue`, fixed-input fixtures in
    `crates/openember-graph/tests/v069_web_volume_math.rs` and
    `web/scripts/check-node-kinds.mjs`). v0.70.0 item 7 applies the
    active wired chain to a copy of the packed/raw viewport fields before
    upload up to 64³ (solver payload untouched): Blur, Remap, Transform/Slice,
    Volume Remap/Blend/Blur; runtime generic modulator writes are applied to a
    cloned graph first and the saved graph stays unchanged. v0.71.0 item 2
    moves the pass into the existing solver Web Worker (main-thread fallback
    only for `?worker=0`; `docs/measurements/v0.71.0-item2.md`); item 3 reads
    live pressure for Volume Remap; item 4 uses the processed volume as the
    Blend second operand. Limits: skipped above 64³ with the plan shown only;
    no age channel; Volume Blur is per field cell with simplified style reach;
    velocity is not transformed; with one web solver volume Blend Mix/Max
    self-blend keep the first operand.
    `docs/measurements/v0.70.0-item7.md`.
- `render`, `simulation`, `emitter`, `particle_emitter`, `burst`, `shape`,
  `force`, `collider` and `cylinder_collider` are handled by the web app's own
  panels and solver path; they are not duplicated here.


## v0.64.0 parity rows

| Area | Web before v0.64.0 | Web now | Desktop parity | Still differs / limits | Proof |
| --- | --- | --- | --- | --- | --- |
| Modulator writes, rate and follow-ups | Fixed 60 fps; stored collider solids/domain configs; probe accepted 1.5 for integer targets; test read caller project | Timeline fps `document.timeline.fps`; runtime collider voxelisation and domain configs feed each step and survive view-only rebuilds; typed JS probe validation including all shape/remap/camera/cycle paths; engine test reads `engine.project`; notes separate display and live Rust evaluation | Same `apply_modulation` maths and timeline fps on desktop stepping and CLI profile; desktop-pinned tests | Sprite flight reads the runtime-compiled emitters, forces and colliders since v0.65.0 (#108), with live size and force-strength probes (v0.68.0 item 2); Preferences updates both Simulation `frame_rate` and timeline `fps`, but the Simulation node Timestep control can change `frame_rate` independently, and modulator seconds use timeline `fps` | `crates/openember-graph/tests/v064_modulator_rate.rs` (2 passed); `openember-web` 15 passed (live-engine, domain, rate tests); collider solid cells 8 -> 912 and density sum 4088 -> 3184; domain density sum 99.19378 -> 99.735535, view switch 76.89729 unchanged; param tests 4, node-kind checks 123; `docs/measurements/v0.64.0-item1.md`, `v0.64.0-item6.md` |
| Flame colour ramp | Flame shader used only gas-temperature blackbody; ramp changed exposed look only | Wired colour graph's evaluated ramp drives flame colour; blackbody fallback when unwired; zero strength leaves prior look, age_field uses 0..1000, inverted temperature reflects about 1220 | Desktop cross-check fixtures for ramp colour sampling and review edge cases | No hardware GPU claim; positive ramp strength is treated as 1, not a scale | `web/src/renderer.js`; flame probe 0 -> 763 changed pixels (meanAbs 0 -> 0.00458, maxDelta 0 -> 0.4235; WebGL 1 925 pixels); colour_map tests 10, node-kind checks 80; 12 before/after 1440x900 stills; `docs/measurements/v0.64.0-item2.md` |
| `pressure_tolerance` on GPU | CPU-only early exit; GPU ran every configured sweep | GPU residual readback and early exit with the same tolerance semantics; CPU unchanged | Same tolerance rule as CPU | Software Vulkan only; no hardware Vulkan adapter claim | `docs/measurements/v0.64.0-item3.md`: 128³ software-Vulkan 13 interleaved frames per mode, median / min / max CPU tolerance 73.505 / 61.892 / 88.093 ms, CPU full 78.289 / 65.463 / 85.332 ms, GPU tolerance 1727.663 / 1533.459 / 1860.365 ms, GPU full 2168.687 / 1986.007 / 2267.341 ms |
| Restriction on thin grids | Issue #61 factor `h² × 4` on all axes diverges for one-cell axes | Per-axis restriction factor with thin-grid regression test | 2:1 cubic levels bit-identical (16³ golden hash); uneven cubic levels use the per-axis factor | Thin-shaped grids covered by regression test, not a visual production claim; GPU thin path not run locally (CI software Vulkan only) | `docs/measurements/v0.64.0-item4.md`: 32x1x1 4.506853e-2 -> 3.151444e-2, 128x8x128 2.771182e-1 -> 1.829803e-2, golden hash `0x6847f2ecfced4c1b` unchanged |
| Particle ZIP resume after reload | Session-only `previousZip` cache; reload lost the archive | Last particle ZIP kept in IndexedDB, offered back after reload with manifest, existing frames reused; real-file reload test | Same ZIP/manifest format and resume rule as desktop folder export | Folder picker path driven in a real browser check for GIF/layer EXR (v0.68.0 item 6); the OS dialog itself needs an owner eye-check; STORE archives only; only the last ZIP in this browser profile is stored | `docs/measurements/v0.64.0-item5.md`: 8/8 checks, 221,981-byte ZIP reused 3 frames (manifest `resumed: 3`), fresh fallback 221,981 bytes |
