# Screenshots from a real window

`assets/screenshots/ui_primer_performance_dark_1440x900.png`,
`ui_primer_performance_light_1440x900.png`,
`ui_primer_statistics_v048_dark_1440x900.png`,
`ui_primer_statistics_v048_light_1440x900.png`,
`ui_primer_sizes_v048_dark_1440x900.png` and
`ui_primer_sizes_v048_light_1440x900.png` (v0.48.0) are fresh headless UI
captures at **1440x900** on Mesa lavapipe (LLVM 20.1.2) software Vulkan on
cloud VM `uw5bp8rgty` (no hardware GPU), taken from the release build with
`--ui-shot --size 1440x900` and `--view profile`, `statistics` and `sizes`,
dark and light (`OPENEMBER_LIGHT=1` for light). All six were viewed before
release and their PNG headers read back as 1440x900. No typed glyphs or emoji
are used; all icons are Octicons SVG, and Primer light and dark tokens are used
throughout.

The **performance** captures show the existing Performance panel (J) with the
new solver rows **Grid** (128 × 128 × 128), **Threads** (1 GPU queue), **Bytes a
cell** (88.0 B/cell) and **512³ solver memory** (11.0 GB), above the step-time
breakdown table (Advection, Buoyancy / forces, Vorticity, Pressure projection,
Density, Temperature / combustion, Self-shadow, Particles, Volume raymarch and
UI draw) with min, median, mean, p95, max and sparklines. The **statistics**
captures show the Live statistics window with step time, slowest step, grid
size, threads, substeps, throughput, frame time and solver device on the
128³ software-Vulkan scene. The **sizes** captures show the Simulation
**Grids** list (Density, Velocity, Temperature, Fuel, Custom A, Custom B with
their resolutions, memory and scale dropdowns) in the Node Info panel.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/openember-capture-v048 \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_performance_dark_1440x900.png \
  --size 1440x900 --view profile
```

Repeat for `statistics` and `sizes`, and add `OPENEMBER_LIGHT=1` for light.

`assets/screenshots/ui_primer_particle_freeze_dark_1440x900.png`,
`ui_primer_particle_freeze_light_1440x900.png`,
`ui_primer_particle_sprite_shadows_dark_1440x900.png`,
`ui_primer_particle_sprite_shadows_light_1440x900.png`,
`ui_primer_particle_mesh_collider_dark_1440x900.png` and
`ui_primer_particle_mesh_collider_light_1440x900.png` (v0.47.0) are fresh
headless UI captures at **1440x900** on Mesa lavapipe (LLVM 20.1.2) software
Vulkan on cloud VM `uw5bp8rgty` (no hardware GPU), taken from the release build
with `--ui-shot --size 1440x900` and `--view particle-thresholds`,
`sprite-shadows` and `mesh-collider`, dark and light (`OPENEMBER_LIGHT=1` for
light). All six were viewed before release and their PNG headers read back as
1440x900. No typed glyphs or emoji are used; all icons are Octicons SVG, and
Primer light and dark tokens are used throughout.

The **particle-thresholds** captures show the Particle Emitter **Freeze** tab
with the new **Freeze threshold** (0.8 m/s) and **Unfreeze threshold** (2.4 m/s)
rows after Pause until unfreeze; the viewport shows the particle cloud with
slow puffs held. The **sprite-shadows** captures show the **Rendering** tab
with **Lighting** on, **Sprite shadows** on and **Shadow strength** at 0.65,
with the lit sprite cloud in the viewport. The **mesh-collider** captures show a
Mesh collider loaded from `assets/meshes/funnel.obj` selected in Node Details,
with the OBJ triangle wire shape drawn in the viewport beside the particle
cloud.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/openember-capture-v047 \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_particle_freeze_dark_1440x900.png \
  --size 1440x900 --view particle-thresholds
```

Repeat for `sprite-shadows` and `mesh-collider`, and add `OPENEMBER_LIGHT=1`
for light.

`assets/screenshots/ui_primer_solver_dark_1440x900.png`,
`ui_primer_solver_light_1440x900.png`,
`ui_primer_solver_domain_dark_1440x900.png`,
`ui_primer_solver_domain_light_1440x900.png`,
`ui_primer_solver_running_dark_1440x900.png` and
`ui_primer_solver_running_light_1440x900.png` (v0.45.0) are fresh headless UI
captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken from the release build with
`--ui-shot --size 1440x900 --frame 20` and `--view solver`, `solver-domain`
and `solver-running` (dark and light; `OPENEMBER_LIGHT=1` for light, exported
so the process sees it). All six were viewed before release and their PNG
headers read back as 1440x900. No typed glyphs or emoji are used; all icons
are Octicons SVG, and Primer light and dark tokens are used throughout.

The **solver** captures show the Simulation node's **Solver** tab: the
**Fast**, **Balanced** and **Quality** presets, the Custom summary (48
iterations, relaxation 0.90), the pressure iteration slider and number field
(48), projection relaxation (0.900), the advection scheme dropdown on
**MacCormack**, and the sub-grid strength (0.500), scale (2.500) and octaves
(3) rows, with the Keyframes list below. The **solver-domain** captures show
the two-domain Vortex Plume scene with the **Domain** tab open: the Domains
list (`1 Core 24³ · Replace`, `2 Embers 16³ · Add`), and the Core domain
settings with Projection **Custom**, pressure iterations 48, relaxation
0.900, advection **MacCormack**, sub-grid 0.500 / 2.500 / 3. The
**solver-running** captures show the same two-domain scene at frame 40 with
the composite smoke and fire in the Scene viewport, the Solver tab open
beside it and the timeline below.

`assets/screenshots/ui_primer_domains_dark_1440x900.png`,
`ui_primer_domains_light_1440x900.png`,
`ui_primer_domain_single_dark_1440x900.png`,
`ui_primer_domain_single_light_1440x900.png`,
`ui_primer_domain_list_dark_1440x900.png`,
`ui_primer_domain_list_light_1440x900.png`,
`ui_primer_domain_order_dark_1440x900.png` and
`ui_primer_domain_order_light_1440x900.png` (v0.44.0) are fresh headless UI
captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken from the release build with
`--ui-shot --size 1440x900 --frame 20` and `--view domains`, `domain-single`,
`domain-list` and `domain-order` (dark and light; `OPENEMBER_LIGHT=1` for
light). All eight were viewed before release and their PNG metadata read back
as 1440x900. No typed glyphs or emoji are used; all icons are Octicons SVG.

The **domains** captures show the Vortex Plume scene with two simulation
domains on the Simulation node, the Domain tab open in Node Details with the
Domains list (`1 Core 24³ · Replace`, `2 Embers 16³ · Add`) and the Core rows
(name, enabled, resolution, voxel size, bounds min/max, step scale, substeps,
projection, blend, seed), the viewport domain picker on **Composite** and the
blended DomainRuntime image in the Scene viewport. The **domain-single**
captures have the viewport picker on **Core**: only that domain is uploaded
and its picker button is lit. The **domain-list** captures maximize Node
Details so the whole Domains list, every per-domain control, the viewport
picker row and the Grids list under it are visible without scrolling. The
**domain-order** captures swap the list to `1 Embers 16³ · Add` then
`2 Core 24³ · Replace`, and the composite image changes with the order.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/openember-capture-v044 \
  openember --ui-shot \
  assets/screenshots/ui_primer_domains_dark_1440x900.png \
  --size 1440x900 --view domains --frame 20
```

Repeat for `domain-single`, `domain-list` and `domain-order`, and add
`OPENEMBER_LIGHT=1` for light.

`assets/screenshots/ui_primer_pass_motion_dark_1440x900.png`,
`ui_primer_pass_motion_light_1440x900.png`,
`ui_primer_pass_six_dark_1440x900.png`,
`ui_primer_pass_six_light_1440x900.png`,
`ui_primer_gradient_dark_1440x900.png` and
`ui_primer_gradient_light_1440x900.png` (v0.43.0) are fresh headless UI
captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken with `--ui-shot --size 1440x900` and
`--view pass-motion`, `pass-six` and `gradient` (release build, dark and light;
`OPENEMBER_LIGHT=1` for light). All six were viewed before release and their
PNG metadata read back as 1440x900. No typed glyphs or emoji are used; all
icons are Octicons SVG.

The two **pass-motion** captures show the Render viewport tab on the Vortex
Plume preset with the Render passes panel: Beauty Combined, Density Data,
Temperature Combined, **Velocity Motion Vector** selected and Pressure
Combined, the Velocity row accented, and the viewport showing the real motion
vector flow of the simulation with the Motion Vector badge in the corner. The
two **pass-six** captures show Beauty **Six Point** selected, the Six Point
viewport button lit and the real six-axis lit volume image with its Six Point
badge. The two **gradient** captures show the Render Settings window over Thin
Haze with the directional volumetric light, Shadows and shadow strength,
Density self-shadow, Scattering with scatter colour and anisotropy 0.350, and
the scrolled Emission and density ramps section: **Emission ramp** on over
Temperature with its four-stop purple-magenta-orange gradient bar, colour
swatch, position field and stop buttons 1-4, and **Density ramp** on with its
blue-grey gradient bar and its own stop controls.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/openember-capture-v043 \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_pass_motion_dark_1440x900.png \
  --size 1440x900 --view pass-motion
```

Repeat for `pass-six` and `gradient`, and add `OPENEMBER_LIGHT=1` for light.

`assets/screenshots/ui_primer_tree_dark_1440x900.png`,
`ui_primer_tree_light_1440x900.png`,
`ui_primer_details_reset_dark_1440x900.png`,
`ui_primer_details_reset_light_1440x900.png`,
`ui_primer_command_palette_dark_1440x900.png`,
`ui_primer_command_palette_light_1440x900.png`,
`ui_primer_parameter_palette_dark_1440x900.png` and
`ui_primer_parameter_palette_light_1440x900.png` (v0.42.0) are fresh headless
UI captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken with `--ui-shot --size 1440x900` and
`--view tree`, `filters`, `commands` and `parameters` (40 warm frames, then
the captured frame), dark and light. The tree captures show the collapsible
Node Graph tree on the left with section headers and counts (EMIT, FORCES, SIM,
OUTPUT), feeder rows, the accent selection on Simulation, the corner minimap
with its viewport rectangle, and the lit Scene viewport beside it. The details
captures show the maximized Node Info panel with the `filter rows` live search,
the key-filter Octicon, the `ellipsis` reset / randomize menu open with Reset
this row / this tab / every tab and Randomize this row / this tab / every tab,
the pinned Temperature row (warning Octicon) and the modulated Blend weight row
(green graph Octicon) under the filter. The command palette captures show the
camera search with the recent Frame all command first and Roll picked, each
row with its Octicon, purpose and current shortcut. The parameter palette
captures show the selected Emitter with the `rate` search and Rate x picked,
the selected node's parameters only. The JSON metadata of each PNG was read
back (1440x900); no typed glyphs or emoji are used and all eight images were
viewed before release.

`assets/screenshots/ui_primer_modulators_dark_1440x900.png`,
`ui_primer_modulators_light_1440x900.png`,
`ui_primer_overrides_dark_1440x900.png` and
`ui_primer_overrides_light_1440x900.png` (v0.40.0) are fresh headless UI
captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken with `--ui-shot --size 1440x900 --view
modulator-graph` and `--view overrides` (40 warm frames, then the captured
frame). The two modulators captures show the node graph with an Oscillator
wired into a Force and a Modulator wired into an Emitter, plus the selected
Oscillator Output tab with its **Node** `Force` and **Parameter** `strength`
target pickers and Phase row. The two overrides captures show the Primer Node
Details panel with all four override states on Emitter rows in light and dark:
**Fuel, Smoke Rate** with the none circle badge, **Fuel** with the timeline
diamond badge, **Temperature** with the pinned warning badge and **Blend
weight** with the modulated positive badge, each with its one-click row menu.
No typed glyphs or emoji are used; both views were viewed before release.

`assets/screenshots/ui_primer_profiler_dark_1440x900.png` and
`ui_primer_profiler_light_1440x900.png` (v0.39.0) are fresh headless UI
captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken with `--ui-shot --size 1440x900 --view
profile` (40 warm frames, then the captured frame). They show the Primer
Performance panel in dark and light: the **Performance** header with its
Octicon clock, the `J` hotkey badge, Frame budget (16.0 ms), Stop capture,
Export JSON, the Capturing badge (41 frames, 11 steady), the red over-budget
frame bar, the per-pass table with pass name, Now ms, % frame, Last 120
sparkline, min/median/mean/p95/max and warn column, warning badges for the
frame and total, Total frame row and Capture started footer. No typed glyphs
or emoji are used; both images were viewed before release. The viewport
gizmos are hidden while the panel is open so they cannot draw over it.

`assets/screenshots/ui_primer_timeline_dark_1440x900.png`,
`ui_primer_timeline_light_1440x900.png` and
`ui_primer_render_queue_animation_1440x900.png` (v0.36.0) are fresh headless
UI captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU). The two timeline captures show the maximized
Primer timeline panel in the dark and light themes: the Camera group (position
25 keys from the Turntable, target 2, field of view 2), Simulation (Buoyancy
3 keys: smooth 0.4 -> 3.2 -> 1.0), Emitter (Fuel 2) and Render (Exposure 2,
step) rows, diamond keys, per-row add-key buttons, frame ruler, and the blue
playhead at frame 45 / 119, 0.75 s / 1.98 s, 60 fps, 120 frames, with the
Turntable and Curves toggles. The queue capture shows the Render queue window
with the animated **PNG + MP4** job `campfire_night` #2 running on the worker:
frame 1, 2/72 frames done, 6.6 s elapsed and 232.7 s left, Pause, Cancel and
`worker active`, beside one done and one queued job. The JSON metadata of each
PNG was read back (1440x900) and the images were viewed before release.

`assets/screenshots/ui_primer_project_manager_dark_1440x900.png`,
`ui_primer_project_manager_light_1440x900.png` and
`ui_primer_preset_library_1440x900.png` (v0.35.0) are fresh headless UI
captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU). The Project Manager dark and light captures
show the Primer dialog with four seeded cards in a two-column grid: three
recent files with rendered thumbnails (the Candle, Vortex Plume and Plume
documents saved as two `.ember` projects and one `.json` scene) and one
missing project with a Remove action, plus the search box, toolbar and
per-card Open / Rename / Duplicate / Delete actions. The preset library
capture shows the Library window with the search `smoke` (45 matching
presets), the tag chips, the size / kind / source / sort filter row and cards
with a rendered thumbnail, name, one-line description, folder label and tags;
the six visible thumbnails were warmed on the software renderer in 55.65 s
and the rest of the match list scrolls below.

`assets/screenshots/ui_primer_render_queue_dark_1440x900.png`,
`ui_primer_render_queue_light_1440x900.png`,
`ui_primer_render_queue_running_dark_1440x900.png` and
`ui_primer_render_queue_empty_light_1440x900.png` (v0.34.0) are fresh headless
UI captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken with `--ui-shot --size 1440x900` and the
`queue`, `queue-running` and `queue-empty` views. The dark and light queue
panels show the Primer window, the Add a job form and three sample job cards
(done, failed with its failed frame, queued) seeded for the capture. The
running capture starts a real worker job on `assets/samples/campfire-night.ember`
and shows live progress: frame 1, 2/72 frames done, 7.0 s elapsed and 245.3 s
left. The empty capture shows the empty state with Start queue disabled.

`assets/screenshots/ui_primer_volume_blur_{dark,light}_1440x900.png`,
`ui_primer_volume_remap_{dark,light}_1440x900.png`,
`ui_primer_volume_transform_{dark,light}_1440x900.png`,
`ui_primer_volume_blend_{dark,light}_1440x900.png` and
`ui_primer_mesh_mask_velocity_{dark,light}_1440x900.png` (v0.32.0) are fresh
headless UI captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on
cloud VM `uw5bp8rgty` (no hardware GPU), taken with
`--ui-shot --size 1440x900` and the `volume-blur`, `volume-remap`,
`volume-transform`, `volume-blend` and `mesh-mask-velocity` views. They show
the four split Volume Processing nodes on their full tab sets (Post Process,
Post Modulation, Transform + Slicing Mask, and Blend mode/channel switches)
and the Import panel with the **Velocity gate** checkbox and Mask velocity
X/Y/Z rows.

`assets/screenshots/ui_primer_mesh_animation_{dark,light}_1440x900.png`,
`ui_primer_mesh_rendering_{dark,light}_1440x900.png`,
`ui_primer_force_wind_{dark,light}_1440x900.png`,
`ui_primer_force_vortex_{dark,light}_1440x900.png`,
`ui_primer_force_drag_{dark,light}_1440x900.png` and
`ui_primer_collider_physics_{dark,light}_1440x900.png` (v0.31.0) are fresh
headless UI captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on
cloud VM `uw5bp8rgty` (no hardware GPU), taken with
`--ui-shot --size 1440x900` and the `mesh-animation`, `mesh-rendering`,
`force-wind`, `force-vortex`, `force-drag` and `collider-rows` views. They show
the Mesh Import Playback tab with the 4-frame pulse sequence and shaded mesh in
the viewport, the Rendering tab with colour/opacity/wireframe rows, the Wind,
Vortex and Drag force General tabs with their arrow, ring/axis and box hints in
the viewport, and the Collider Physics tab with Thickness, Gravity, Normal rows
and Ignore collisions.

`assets/screenshots/ui_primer_shade_{dark,light}_1440x900.png`,
`ui_primer_camera_backplate_{dark,light}_1440x900.png`,
`ui_primer_emitter_pressure_{dark,light}_1440x900.png`,
`ui_primer_emitter_visuals_{dark,light}_1440x900.png` and
`ui_primer_export_vdb_{dark,light}_1440x900.png` (v0.30.0) are fresh headless
UI captures at **1440x900** on Mesa lavapipe 25.2.8 software Vulkan on cloud VM
`uw5bp8rgty` (no hardware GPU), taken with `--ui-shot --size 1440x900` and the
`shade`, `camera-backplate`, `emitter-pressure`, `emitter-visuals` and `export`
views. They show the Volume Shade node on its AO (adv) tab with the rows set,
the Camera node on its Backplate tab, the Emitter node on its Pressure and
Visuals tabs (with the coloured emitter outline in the viewport), and the
Export panel on VDB sequence with Compression (zip) and Background (0.25).

`assets/screenshots/ui_primer_freeze_dark_1600x1200.png` and
`ui_primer_freeze_light_1600x1200.png`, plus
`ui_primer_cast_shadows_dark_1600x1200.png` and
`ui_primer_cast_shadows_light_1600x1200.png` (v0.29.0) are headless UI captures
taken with `--ui-shot --view freeze` and `--view cast-shadows` at 1600x1200 on
Mesa lavapipe 25.2.8 software Vulkan on cloud VM `uw5bp8rgty`. They show the
Particle Emitter Freeze tab with the unfreeze rows and the Rendering tab with
the Lighting and Cast Shadows checkboxes.

`assets/screenshots/ui_primer_preview_dark_1600x1200.png` and
`assets/screenshots/ui_primer_preview_light_1600x1200.png` (v0.28.0) are
headless UI captures taken with `--ui-shot`: one egui frame drawn with wgpu
into an offscreen texture through the same `State::draw_ui` path as the
window, at 1600x1200 on Mesa lavapipe software Vulkan (no window or display
server). They show the Preview tab with the live Density, Temperature and
Velocity channel tiles on the Explosion Breakdown sample at frame 40.
`assets/screenshots/ui_primer_export_dark_1600x1200.png` and
`assets/screenshots/ui_primer_export_light_1600x1200.png` (v0.27.0) are the
same kind of headless captures for the Export tab. `assets/screenshots/ui_primer_interactive_dark_1600x1200.png` and
`assets/screenshots/ui_primer_interactive_light_1600x1200.png` (v0.26.0) are
captures of the real OpenEmber window, not an offscreen texture. All were
taken on a Linux cloud VM with no hardware GPU.

## What the pictures show

- **v0.33.0 captures:** the Statistics window (Edit → Statistics…) showing the
  live measured step time, slowest step, grid size 64 × 64 × 64, solver threads
  (`1 (GPU queue)` on the GPU solver under lavapipe), substeps, throughput,
  frame time and solver name, with the Campfire Night sample at `OPENEMBER_GRID=64`:
  `ui_primer_statistics_dark_1440x900.png` and
  `ui_primer_statistics_light_1440x900.png`.
- **v0.32.0 captures:** the split `Volume Processing: Blur` Post Process tab
  (mode, motion blur intensity, per-channel styles, sharpen/dilate arrays and
  softness), `Volume Processing: Remap` Post Modulation tab (source, noise,
  constant, target, operator, ranges, curve and masking), `Volume Processing:
  Transform` with its Transform rows and Slicing Mask tab, `Volume Processing:
  Blend` with mode, factor and Smoke/Temperature/Age switches, and the Mesh
  Import Mask tab with Velocity gate on beside the Mask velocity axes.
- **v0.31.0 captures:** Mesh Import Playback (frame 2 of 4, rate 1.5, preview
  time 0.125 s, shaded blue mesh in the viewport) and Rendering (Show in
  viewport, Shaded fill, Wireframe, Mesh color, Opacity); Wind, Vortex and Drag
  force panels with Direction/Strength, Axis/Radius/Pull and Strength/Mask rows
  plus viewport hints; Collider Physics with Repulsion, Friction, Gravity,
  Thickness, Kill smoke on contact, Ignore collisions and Normal X/Y/Z.
- **v0.30.0 captures:** Volume Shade AO (adv) tab (Enabled, AO intensity, AO
  radius, AO direct scale, AO direct max, AO emissive scale, AO emissive max,
  AO tint); Camera Backplate tab (Backplate, Backplate top, Backplate bottom,
  Gradient) and the summary line naming the lens and `backplate`; Emitter
  Pressure tab (Pressure 2.50, Pressure falloff 0.25 m with its hint) and
  Visuals tab (Show shape, Visual scale 1.50, Display color, Region) with the
  orange emitter outline and dot; Export panel on VDB sequence with
  Compression `zip` and Background `0.25` beside the extra-grid list.
- **v0.29.0 captures:** the Particle Emitter Freeze tab with Emit frozen
  particles, Pause until unfreeze, Unfreeze min simulation force, Unfreeze min
  particles force, Unfreeze on collision and Unfreeze on mask; and the
  Rendering tab with Render particles, Lighting and Cast Shadows.
- The Primer dark theme (default) and the Primer light theme
  (`OPENEMBER_LIGHT=1`), both styled from `@primer/primitives` tokens in
  `crates/openember-ui/src/primer.rs` with the real Octicons in
  `crates/openember-ui/src/icons_data.rs`.
- **v0.28.0 Preview captures:** the Explosion Breakdown sample at frame 40,
  the Preview tab open with the export size card (512 × 288, aspect 1.78),
  channel checkboxes and the measured maxima (max density 1.729, max
  temperature 1.7, max speed 3.12 m/s, front max along z · 128 × 128), and the
  three live tiles (Density, Temperature, Velocity) along the bottom of the
  view.
- **v0.27.0 Export captures:** the showcase `vortex_plume` scene, the Export
  panel open on the MP4 format (`OPENEMBER_EXPORT=mp4`), showing the ffmpeg
  status row and the clear missing-`ffmpeg` line on this VM with Start off.
- **v0.26.0 Preferences captures:** the Campfire Night sample, whose eight
  Emitter nodes feed one Simulation.
- The Preferences panel open on the **Interactive performance** section, with
  **While orbiting or scrubbing** set to **Quarter** (the v0.26.0 capture
  hook `OPENEMBER_PREFERENCES=1`, `OPENEMBER_INTERACTIVE_SCALE=quarter`).
- The older v0.25.0 captures `ui_primer_dark_1600x1200.png` and
  `ui_primer_light_1600x1200.png` show Emitter 1 on the Emission tab with the
  Blend weight row and remain in `assets/screenshots/`.

## How they were captured

v0.35.0 captures (headless, no display server, release build):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/lvp.json
export LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu
export XDG_DATA_HOME=/tmp/openember-shot-home
OPENEMBER_LIBRARY_SEARCH=candle ./target/release/openember --ui-shot assets/screenshots/ui_primer_project_manager_dark_1440x900.png --size 1440x900 --view manager
OPENEMBER_LIBRARY_SEARCH=candle OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_project_manager_light_1440x900.png --size 1440x900 --view manager
export XDG_DATA_HOME=/tmp/openember-lib-home
OPENEMBER_LIBRARY_SEARCH=smoke ./target/release/openember --ui-shot assets/screenshots/ui_primer_preset_library_1440x900.png --size 1440x900 --view library
```

`--view manager` seeds two `.ember` projects and one `.json` scene (with the
Candle, Vortex Plume and Plume documents) plus one missing entry in the temp
data folder's recent list and warms their thumbnails; `--view library` opens
the Library window. `OPENEMBER_LIBRARY_SEARCH` narrows the thumbnail warm to
the cards the capture shows so the CPU software renderer finishes quickly.

v0.36.0 captures (headless, no display server, release build):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/lvp.json
export LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu
export OPENEMBER_LIBRARY_SEARCH=vortex_plume
./target/release/openember --ui-shot assets/screenshots/ui_primer_timeline_dark_1440x900.png --size 1440x900 --view timeline
OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_timeline_light_1440x900.png --size 1440x900 --view timeline
export OPENEMBER_GRID=64
./target/release/openember --ui-shot assets/screenshots/ui_primer_render_queue_animation_1440x900.png --size 1440x900 --view queue-running
```

`--view timeline` loads `vortex_plume`, fills camera, simulation, emitter and
render keys including a Turntable orbit, and maximizes the timeline at frame
45. `--view queue-running` starts a real animated PNG + MP4 job on
`assets/samples/campfire-night.ember` and waits for two finished frames.

v0.34.0 captures (headless, no display server, release build):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/lvp.json
export LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu
export OPENEMBER_GRID=64
./target/release/openember --ui-shot assets/screenshots/ui_primer_render_queue_dark_1440x900.png --size 1440x900 --view queue
OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_render_queue_light_1440x900.png --size 1440x900 --view queue
./target/release/openember --ui-shot assets/screenshots/ui_primer_render_queue_running_dark_1440x900.png --size 1440x900 --view queue-running
OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_render_queue_empty_light_1440x900.png --size 1440x900 --view queue-empty
```

`--view queue` seeds done, failed and queued sample jobs in a temporary queue
file; `--view queue-running` starts a real job on the worker and waits for two
finished frames; `--view queue-empty` has no jobs.

v0.33.0 captures (headless, no display server, release build):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/root/usr/share/vulkan/icd.d/lvp_icd.json
export LD_LIBRARY_PATH=/tmp/vkroot/root/usr/lib/x86_64-linux-gnu
export OPENEMBER_GRID=64
./target/release/openember --ui-shot assets/screenshots/ui_primer_statistics_dark_1440x900.png --size 1440x900 --view statistics
OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_statistics_light_1440x900.png --size 1440x900 --view statistics
```

v0.32.0 captures (headless, no display server, release build):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/root/usr/share/vulkan/icd.d/lvp_icd.json
export LD_LIBRARY_PATH=/tmp/vkroot/root/usr/lib/x86_64-linux-gnu
for view in volume-blur volume-remap volume-transform volume-blend mesh-mask-velocity; do
  ./target/release/openember --ui-shot assets/screenshots/ui_primer_${view//-/_}_dark_1440x900.png --size 1440x900 --view "$view"
  OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_${view//-/_}_light_1440x900.png --size 1440x900 --view "$view"
done
```

v0.31.0 captures (headless, no display server, release build):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/root/usr/share/vulkan/icd.d/lvp_icd.json
export LD_LIBRARY_PATH=/tmp/vkroot/root/usr/lib/x86_64-linux-gnu
for view in mesh-animation mesh-rendering force-wind force-vortex force-drag collider-rows; do
  ./target/release/openember --ui-shot assets/screenshots/ui_primer_${view//-/_}_dark_1440x900.png --size 1440x900 --view "$view"
  OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_${view//-/_}_light_1440x900.png --size 1440x900 --view "$view"
done
```

v0.30.0 captures (headless, no display server, release build):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/root/usr/share/vulkan/icd.d/lvp_icd.json
export LD_LIBRARY_PATH=/tmp/vkroot/root/usr/lib/x86_64-linux-gnu
./target/release/openember --ui-shot assets/screenshots/ui_primer_shade_dark_1440x900.png --size 1440x900 --view shade
OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_shade_light_1440x900.png --size 1440x900 --view shade
./target/release/openember --ui-shot assets/screenshots/ui_primer_camera_backplate_dark_1440x900.png --size 1440x900 --view camera-backplate
./target/release/openember --ui-shot assets/screenshots/ui_primer_emitter_pressure_dark_1440x900.png --size 1440x900 --view emitter-pressure
./target/release/openember --ui-shot assets/screenshots/ui_primer_emitter_visuals_dark_1440x900.png --size 1440x900 --view emitter-visuals
./target/release/openember --ui-shot assets/screenshots/ui_primer_export_vdb_dark_1440x900.png --size 1440x900 --view export
```

Repeat each with `OPENEMBER_LIGHT=1` for the light theme. `OPENEMBER_EXPORT=vdb`
is the default for `--view export`; the capture hook sets Compression zip and
Background 0.25 so both new rows show a value.

v0.29.0 captures (headless, no display server):

```sh
export VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json
export LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu
./target/release/openember --ui-shot assets/screenshots/ui_primer_freeze_dark_1600x1200.png --size 1600x1200 --view freeze
OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_freeze_light_1600x1200.png --size 1600x1200 --view freeze
./target/release/openember --ui-shot assets/screenshots/ui_primer_cast_shadows_dark_1600x1200.png --size 1600x1200 --view cast-shadows
OPENEMBER_LIGHT=1 ./target/release/openember --ui-shot assets/screenshots/ui_primer_cast_shadows_light_1600x1200.png --size 1600x1200 --view cast-shadows
```

v0.28.0 Preview captures (headless, no display server):

```sh
LD_LIBRARY_PATH=/path/to/lavapipe/libs \
VK_ICD_FILENAMES=/path/to/lvp.json \
WGPU_BACKEND=vulkan \
OPENEMBER_PROJECT=assets/samples/explosion-breakdown.ember \
./target/release/openember --ui-shot assets/screenshots/ui_primer_preview_dark_1600x1200.png --size 1600x1200 --view preview --frame 40
```

Add `OPENEMBER_LIGHT=1` for the light theme. `--view preview` switches the
viewport to the Preview tab and the frame is solved before the capture.

v0.27.0 Export captures (headless, no display server):

```sh
LD_LIBRARY_PATH=/path/to/lavapipe/libs \
VK_ICD_FILENAMES=/path/to/lvp_icd.json \
WGPU_BACKEND=vulkan \
OPENEMBER_EXPORT=mp4 \
./target/release/openember --ui-shot assets/screenshots/ui_primer_export_dark_1600x1200.png --size 1600x1200 --view export
```

Add `OPENEMBER_LIGHT=1` for the light theme. `OPENEMBER_EXPORT=mp4` also opens
the Export panel on MP4 with the missing-`ffmpeg` message and Start off when
`ffmpeg` is not on the `PATH`.

The v0.26.0 real-window run used the release build of the app (`cargo build --release -p
openember-app`) with the software Vulkan ICD file pointed at
`libvulkan_lvp.so` and `WGPU_BACKEND=vulkan`. A virtual X server holds the
1600x1200 screen:

```sh
Xvfb :99 -screen 0 1600x1200x24 -nolisten tcp &
export DISPLAY=:99
export VK_ICD_FILENAMES=/path/to/lvp.json   # ICD with library_path to libvulkan_lvp.so
export WGPU_BACKEND=vulkan
```

Dark theme (v0.27.0 Export capture):

```sh
OPENEMBER_WINDOW=1600x1200 \
OPENEMBER_PROJECT=assets/samples/campfire-night.ember \
OPENEMBER_EXPORT=mp4 \
OPENEMBER_PAUSED=1 \
./target/release/openember
```

Light theme: the same command with `OPENEMBER_LIGHT=1`.

Dark theme (v0.26.0 Preferences capture):

```sh
OPENEMBER_WINDOW=1600x1200 \
OPENEMBER_PROJECT=assets/samples/campfire-night.ember \
OPENEMBER_PREFERENCES=1 \
OPENEMBER_INTERACTIVE_SCALE=quarter \
OPENEMBER_PAUSED=1 \
./target/release/openember
```

Light theme: the same command with `OPENEMBER_LIGHT=1`.

After the window has drawn its frame (about 30 to 40 s on lavapipe at
1600x1200), the root window is read with `xwd -root -silent -out dark.xwd`
and the XWD image is converted to PNG. The `OPENEMBER_WINDOW`,
`OPENEMBER_PROJECT`, `OPENEMBER_PREFERENCES`, `OPENEMBER_INTERACTIVE_SCALE`,
`OPENEMBER_PAUSED`, `OPENEMBER_NODE_TAB`, `OPENEMBER_SELECT` and
`OPENEMBER_EXPORT` variables are capture hooks in `crates/openember-app/src/startup.rs`; the app itself needs
no test-only rendering path. `--ui-shot out.png --size 1600x1200 --view
interactive` draws the same Preferences section headlessly.

## v0.37.0 render quality captures

Fresh 1440×900 headless captures on `uw5bp8rgty` under software Vulkan
(lavapipe), from the release build with `--ui-shot <path> --size 1440x900
--view <view>`:

- `assets/screenshots/ui_primer_render_settings_dark_1440x900.png`: the one
  Primer Render Settings panel (Edit → Render settings…) in the dark theme,
  open over the Thin Haze preset. It shows the Volumetric light section (type
  Point/Directional, Light on, colour, intensity, shadow density, angle,
  direction), Density self-shadow (switch, strength, self-shadow steps, light
  march steps), Motion blur (mix, shutter angle, samples), and Tone mapping and
  bloom (Linear/Filmic/ACES preset, exposure, gamma, bloom strength, threshold
  and radius). Octicon section icons only; a light gizmo is visible in the
  viewport behind.
- `assets/screenshots/ui_primer_render_settings_light_1440x900.png`: the same
  panel in the Primer light theme.
- `assets/screenshots/ui_primer_lit_render_dark_1440x900.png`: the Dusk Plume
  preset with one directional Volumetric Light (warm colour, intensity 10,
  angle 14°, shadow density 2.4) and density self-shadow on, in the dark
  theme. The plume has a bright lit crown and a dark self-shadowed core with
  a warm lit underside.
- `assets/screenshots/ui_primer_lit_render_light_1440x900.png`: the same lit
  render in the light theme.

Capture command (dark; add `OPENEMBER_LIGHT=1` for light):

```sh
XDG_DATA_HOME=/tmp/openember-capture ./target/release/openember \
  --ui-shot render_settings_dark.png --size 1440x900 --view render-settings
XDG_DATA_HOME=/tmp/openember-capture ./target/release/openember \
  --ui-shot lit_render_dark.png --size 1440x900 --view lit-render
```

## v0.46.0 render settings and AOV captures

Fresh 1440×900 headless captures on `uw5bp8rgty` under **software Vulkan**
(lavapipe 25.2.8, llvmpipe, device type Cpu; no hardware GPU), from the release
build with `--ui-shot <path> --size 1440x900 --frame 20 --view <name>` and
`OPENEMBER_LIGHT=1` for the light theme. All six were viewed before release and
read back as 1440x900.

- `assets/screenshots/ui_primer_render_tab_{dark,light}_1440x900.png`: Node
  Details on the Render node's **Render** tab with the new Render settings
  group (Resolution 512, Samples 32, Render quality high), Lighting with key
  azimuth 24, elevation 52, key temperature 3000, key and ambient colours,
  ambient light 0.080, Shadows on, Shadow strength 1.000 and Shadow softness
  0.550, and the Self shadow rows below. The header shows exposure 1.40 and
  the Reinhard grade.
- `assets/screenshots/ui_primer_render_ramps_{dark,light}_1440x900.png`: the
  same Render tab scrolled to Exposure adjustment 1.400, Gamma 2.200, Tone map
  **reinhard**, Emission intensity ramps with the temperature and density
  stop editors (colour swatches, positions, values, **+ Add stop** and
  **Delete stop** Octicon buttons), the Render Passes output list including
  the new emission, motion-vector, normal, shadow and scattering passes, and
  the Export all passes switch.
- `assets/screenshots/ui_primer_aov_export_{dark,light}_1440x900.png`: the
  Export window on **Format: EXR with all passes** over the Node Graph. All
  ten core AOVs are ticked (Beauty, Emission, Density, Temperature, Velocity,
  Motion Vector, Depth, Normal, Shadow, Scattering), the legacy Fuel, Pressure
  and Six Point terms are unticked, the layers line reads `beauty, emission,
  density, temperature, velocity, motion_vector, depth, normal, shadow,
  scattering`, and the caption says all passes renders the beauty pass plus
  every ticked AOV as its own EXR layer.

All icons are Octicons SVG; no typed glyphs or emoji. Primer light and dark
tokens are used throughout. Capture command (dark; export `OPENEMBER_LIGHT=1`
for light):

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
OPENEMBER_THEME=primer XDG_DATA_HOME=/tmp/openember-capture-v046 \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_render_tab_dark_1440x900.png \
  --size 1440x900 --view render-tab --frame 20
```

## v0.38.0 animation curves captures

Fresh 1440×900 headless captures on `uw5bp8rgty` under software Vulkan
(lavapipe), from the release build with `--ui-shot <path> --size 1440x900
--view curve-editor`:

- `assets/screenshots/ui_primer_curve_editor_dark_1440x900.png`: the Primer
  Curve editor in the dark theme over the timeline panel. The left pane is the
  editable key list (frame, value and interpolation fields, a jump button and a
  delete button per key). The right pane has one row per animated channel with
  the sampled curve, grid, playhead, diamond keys and round Bezier handles on
  the Bezier key. The timeline below shows Snap, the snap step, Fit keys, Reset
  zoom, zoom/pan, Loop in/out, the shaded loop area with its marks, previous
  and next key buttons and Maximize.
- `assets/screenshots/ui_primer_curve_editor_light_1440x900.png`: the same
  curve editor and timeline in the Primer light theme.

## v0.41.0 export variations and solver captures

Fresh 1440×900 headless captures on `uw5bp8rgty` under **software Vulkan**
(lavapipe 25.2.8, llvmpipe, device type Cpu; no hardware GPU), from the
release build with `--ui-shot <path> --size 1440x900 --view <name>` and
`OPENEMBER_LIGHT=1` for the light theme. All four were viewed before release.

- `assets/screenshots/ui_primer_variations_dark_1440x900.png`: the Export
  variations window in the dark theme over the graph. The plan card shows the
  seed (7), count (6) and the summary "3 parameter(s) vary · 6 row(s)". Every
  row of the 13-parameter catalog has an enable checkbox, an Octicon, the
  `Min/max` and `Step` mode buttons, and `Min`, `Max`, `Step` fields; the three
  enabled rows are Projection iterations, Sub-grid turbulence and Grid
  resolution. The preview list shows all six rows with variation name, row
  seed, the varied values, the output folder and a Use button.
- `assets/screenshots/ui_primer_variations_light_1440x900.png`: the same
  window in the Primer light theme.
- `assets/screenshots/ui_primer_solver_dark_1440x900.png`: Node Info
  maximized on the Simulation node's Solver tab in the dark theme, showing the
  Fast / Balanced / Accurate preset buttons with a check on Balanced, and the
  Octicon rows for Pressure iterations (20), Projection smooth weight (1.000),
  MacCormack advection (on), Sub-grid turbulence strength (0.350) and
  Sub-grid turbulence scale (4.000), with the shared override chips.
- `assets/screenshots/ui_primer_solver_light_1440x900.png`: the same Solver
  panel in the Primer light theme.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/openember-capture-v041 \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_variations_dark_1440x900.png \
  --size 1440x900 --view variations
```

Use `--view solver` for the Solver panel and prefix
`OPENEMBER_LIGHT=1` for the light captures.

## v0.52.0 Benchmark compare captures

Six 1440×900 captures were generated from the **release** binary at
`3a19eabb5` under software Vulkan (Mesa lavapipe on cloud VM `uw5bp8rgty`, no
hardware GPU) with `--ui-shot assets/screenshots/<file> --size 1440x900 --view
<name>` and `OPENEMBER_LIGHT=1` for the light theme, using
`XDG_DATA_HOME=/tmp/openember-capture-v052`. All six were viewed before
release and their PNG headers read back as 1440×900. The **report** and
**running** views show the shipped measured report
`docs/benchmarks/v0.52.0.json` compared with the stored baseline
`docs/benchmarks/v0.51.0.json`; the empty view shows only the empty state.
All icons are Octicon SVGs, the panel uses Primer light and dark tokens, and
no typed glyphs or emoji are used.

- `assets/screenshots/ui_primer_bench-empty_v052_dark_1440x900.png` and
  `ui_primer_bench-empty_v052_light_1440x900.png`: the Performance window with
  the **Benchmark** tab active, the **Baseline** row (`bench-baseline.json`,
  **Load baseline**), **Run benchmark**, and the empty state “No benchmark has
  run yet”; no values are shown.
- `assets/screenshots/ui_primer_bench-report_v052_dark_1440x900.png` and
  `ui_primer_bench-report_v052_light_1440x900.png`: the measured report with
  baseline `docs/benchmarks/v0.51.0.json` loaded, metadata grid (machine
  `uw5bp8rgty`, Ubuntu 24.04.5 LTS, CPU, GPU none found, driver none found,
  commit `3a19eabb5`, 0.52.0, 7 measured / 1 skipped), the clear red **FAIL:
  4 cases regressed more than 10.0% against the baseline** line, and the case
  table with full case names, values, the **Compare with baseline** column
  and the machine/detail column; the viewport row is `skipped` with the
  no-GPU-adapter reason and its comparison cell is `skipped`.
- `assets/screenshots/ui_primer_bench-running_v052_dark_1440x900.png` and
  `ui_primer_bench-running_v052_light_1440x900.png`: a benchmark run in
  flight, with the **Run benchmark** button disabled, the “Running
  benchmark…” line and the last report and comparison still shown.

Capture command:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/openember-capture-v052 \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_bench-report_v052_dark_1440x900.png \
  --size 1440x900 --view bench-report
```

Use `--view bench-empty` or `--view bench-running` for the other two views and
prefix `OPENEMBER_LIGHT=1` for the light captures.

## v0.51.0 Benchmark tab captures

Six 1440×900 captures were generated from the **release** binary at
`6df14f1b8` under software Vulkan (Mesa lavapipe on cloud VM `uw5bp8rgty`, no
hardware GPU) with `--ui-shot assets/screenshots/<file> --size 1440x900 --view
<name>` and `OPENEMBER_LIGHT=1` for the light theme. All six were viewed before
release and their PNG headers read back as 1440×900. The **report** and
**running** views load the shipped measured report
`docs/benchmarks/v0.51.0.json` (VM CPU `uw5bp8rgty`: 7 measured, 1 skipped);
the empty view shows only the empty state. All icons are Octicon SVGs and the
panel uses Primer light and dark tokens with no typed glyphs or emoji.

- `assets/screenshots/ui_primer_bench_empty_dark_1440x900.png` and
  `ui_primer_bench_empty_light_1440x900.png`: the Performance window with the
  **Benchmark** tab active, **Run benchmark** button and the empty state
  “No benchmark has run yet”; no values are shown.
- `assets/screenshots/ui_primer_bench_report_dark_1440x900.png` and
  `ui_primer_bench_report_light_1440x900.png`: the measured report with the
  metadata grid (machine `uw5bp8rgty`, Ubuntu 24.04.5 LTS, CPU, GPU none
  found, driver none found, commit `6df14f1b8`, 0.51.0, 7 measured / 1 skipped)
  and the case table with each value and the machine name; the viewport row is
  `skipped` with the no-GPU-adapter reason.
- `assets/screenshots/ui_primer_bench_running_dark_1440x900.png` and
  `ui_primer_bench_running_light_1440x900.png`: a benchmark run in flight, with
  the **Run benchmark** button disabled, the “Running benchmark…” line and the
  last report still shown.

Capture command:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/openember-capture-v051 \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_bench_report_dark_1440x900.png \
  --size 1440x900 --view bench-report
```

Use `--view bench-empty` or `--view bench-running` for the other two views and
prefix `OPENEMBER_LIGHT=1` for the light captures.

## v0.50.0 VDB sequence, remap and composite captures

Six 1440×900 headless captures were generated from the **debug** binary under
software Vulkan (Mesa lavapipe on the cloud VM) with `--ui-shot <path> --size
1440x900 --view <name>` (`vdb-sequence`, `vdb-remap`, `vdb-composite`) and
`OPENEMBER_LIGHT=1` for the light theme. All six were viewed before release.
They use the real three-frame sample in `samples/vdb/sequence/`
(`fireball_0000.vdb`..`fireball_0002.vdb`, 32³, 0.0675 m voxel, all four
grids), loaded as one VDB Import node with Sequence on, frames 0–2, padding 4,
frame 1 or 2 shown, Trilinear resampling, and Composition Max (sequence view)
or Add (remap and composite views); the Fuel field row is mapped to the file's
`temperature` grid.

- `assets/screenshots/ui_primer_vdb_sequence_dark_1440x900.png` and
  `ui_primer_vdb_sequence_light_1440x900.png`: the VDB Import node selected in
  dark and light, with the node summary (`32×32×32 · density source · scale
  0.85 · frames 0–2 (3) · trilinear`), the **File sequence** section with
  Sequence ticked, `3 frame(s) · showing frame 1`, Start frame 0, End frame 2,
  Frame padding 4 and the Loop / Once / Ping-pong playback selector with
  Octicons, beside the composed volume in the viewport.
- `assets/screenshots/ui_primer_vdb_remap_dark_1440x900.png` and
  `ui_primer_vdb_remap_light_1440x900.png`: the inspector scrolled to
  **Source and field mapping** (Source Density/Temperature/Fuel; Density field
  `density` active, Temperature field `temperature` active, Fuel field
  `temperature` active) and **Resample and composition** (Nearest/Trilinear
  with Trilinear active; Union/Add/Max with Add active), followed by Scale
  0.850, Threshold 0.001 and Position offset X, beside the composed volume.
- `assets/screenshots/ui_primer_vdb_composite_dark_1440x900.png` and
  `ui_primer_vdb_composite_light_1440x900.png`: the viewport maximized to show
  the simulation and the added imported sequence volume together.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/v050-shot-home \
  /tmp/openember-target/debug/openember --ui-shot \
  assets/screenshots/ui_primer_vdb_sequence_dark_1440x900.png \
  --size 1440x900 --view vdb-sequence --frame 1

# light: prefix OPENEMBER_LIGHT=1
# other views: --view vdb-remap --frame 2, --view vdb-composite --frame 2
```

## v0.56.0 browser parity captures (Chromium, software GL)

Four 1440×900 headless Chromium captures from `web/scripts/check-web.mjs` on
the `0.56.0-web.1` build (commit `8a5c3a5` in the browser header; core 0.56.0,
bridge `openember-web 0.56.0`) on the cloud VM `rh0l6v20ah` with SwiftShader
software GL, no hardware GPU. All four were viewed on 2026-12-29 before
release; the full browser check passed 163/163 with zero page errors.

- `web/checks/web-parity-force.png`: the Force panel with falloff shape rows
  and mask over the foggy background, with the check project open; dark theme.
- `web/checks/web-parity-collider.png`: the Collider panel and the SVG box
  outline with centre move ring and +X/+Y/+Z resize handles around the fire;
  dark theme.
- `web/checks/web-parity-curves.png`: the Emitter panel with the Emission
  curves editor: Copy both curves / Paste both curves, Density curve enabled,
  per-row Copy/Paste/Mirror/Reverse/Reset to 1/Add point, and the Linear /
  Ease in / Ease out / Pulse presets row; dark theme.
- `web/checks/web-parity-materials.png`: the Render panel with Sky HDR
  `sky_dusk.hdr` loaded (64×32) and the parsed top/horizon/bottom bands in the
  status line; dark theme.

The six desktop v0.55.4 captures below are regenerated from the merged tree.

## v0.55.4 force falloff shape, collider handles and curve tools captures

Six 1440×900 headless captures were regenerated from the merged main tree at
commit `8a5c3a50d` (v0.55.4 base, before the v0.56.0 version bump) under
software Vulkan (lavapipe 25.2.8, llvmpipe LLVM 20.1.2) on `rh0l6v20ah` with
`--ui-shot <path> --size 1440x900 --view <name>` (`force-falloff-shape`,
`collider-handles`, `emitter-curve-tools`) and `OPENEMBER_LIGHT=1` for the
light theme. All six were viewed again on 2026-12-29 before the v0.56.0
release; the images replace the earlier `54b7dbce4` captures.

- `assets/screenshots/ui_primer_force_falloff_shape_dark_1440x900.png` and
  `ui_primer_force_falloff_shape_light_1440x900.png`: the Turbulence Force
  inspector with Strength 3.60, Frequency (1/m) 0.70, Time scale 1.50, Animated
  on, Octaves 3, Seed 42, Falloff 0.45, Inverse smooth, **Falloff shape
  cylinder**, beside the viewport with cylinder bounds and the 3×3×3 noise
  guide; Primer dark and light.
- `assets/screenshots/ui_primer_collider_handles_dark_1440x900.png` and
  `ui_primer_collider_handles_light_1440x900.png`: the selected box Collider
  with its outline, centre move ring and +X/+Y/+Z resize handles, General rows
  (Size X/Y/Z, Open face, Thickness) and the graph tree; Primer dark and light.
- `assets/screenshots/ui_primer_emitter_curve_tools_dark_1440x900.png` and
  `ui_primer_emitter_curve_tools_light_1440x900.png`: the Primer Curve editor
  Emitter curves tab with Copy both curves, Paste both curves, per-row
  Copy/Paste/Mirror/Reverse, the Linear / Ease in / Ease out / Pulse presets
  row and both curves; Primer dark and light.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/oe54-sysroot/usr/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/oe54-sysroot/usr/share/vulkan/icd.d/lvp_icd.json \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_force_falloff_shape_dark_1440x900.png \
  --size 1440x900 --view force-falloff-shape
```

Use `--view collider-handles` or `--view emitter-curve-tools` for the other
views and prefix `OPENEMBER_LIGHT=1` for the light captures.

## v0.53.0 adaptive CFL, turbulence force and emitter curve captures

Six 1440×900 headless captures were generated from the release binary at commit
`bec8bacf5` under software Vulkan (lavapipe) with `--ui-shot <path> --size
1440x900 --view <name>` (`adaptive-substeps`, `turbulence-force`,
`emitter-curve-editor`) and `OPENEMBER_LIGHT=1` for the light theme. All six
were viewed before release.

- `assets/screenshots/ui_primer_adaptive_substeps_dark_1440x900.png` and
  `ui_primer_adaptive_substeps_light_1440x900.png`: Simulation → Simulation
  tab with Adaptive substeps on, CFL number 0.35, Max substeps 6 and Fixed
  substeps 2, in Primer dark and light.
- `assets/screenshots/ui_primer_turbulence_force_dark_1440x900.png` and
  `ui_primer_turbulence_force_light_1440x900.png`: the Turbulence Force node
  selected beside the graph and running viewport, with Strength 3.20,
  Frequency (1/m) 0.50, Time scale 1.50, Animated on and Octaves 3.
- `assets/screenshots/ui_primer_emitter_curve_editor_dark_1440x900.png` and
  `ui_primer_emitter_curve_editor_light_1440x900.png`: the Primer Curve editor
  Emitter curves tab with four-point density and temperature curves, point
  labels, Add point and Reset to 1.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/oe53-sysroot/usr/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/oe53-sysroot/usr/share/vulkan/icd.d/lvp_icd.json \
  /tmp/openember-target/release/openember --ui-shot \
  assets/screenshots/ui_primer_emitter_curve_editor_dark_1440x900.png \
  --size 1440x900 --view emitter-curve-editor
```

Use `--view adaptive-substeps` or `--view turbulence-force` for the other two
views and prefix `OPENEMBER_LIGHT=1` for the light captures.

## v0.49.0 VDB export, import and viewport captures

Six 1440×900 headless captures were generated from the **debug** binary under
software Vulkan (lavapipe) with `--ui-shot <path> --size 1440x900 --view
<name>` (`vdb-export`, `vdb-import`, `vdb-viewport`) and `OPENEMBER_LIGHT=1`
for the light theme. All six were viewed before release.

- `assets/screenshots/ui_primer_vdb_export_dark_1440x900.png` and
  `ui_primer_vdb_export_light_1440x900.png`: the Export panel with Format set
  to VDB sequence, a **Fields** row of four Primer checkboxes (Density,
  Temperature, Fuel, Velocity, all ticked), Frames 0–120, **Destination
  folder** set to `out` directly below Format, Compression and Background,
  with Octicon SVGs only and CSS-drawn chevrons.
- `assets/screenshots/ui_primer_vdb_import_dark_1440x900.png` and
  `ui_primer_vdb_import_light_1440x900.png`: the VDB Import node selected in
  the dark and light themes, with the volume icon, grid size and voxel line,
  **Source** Density/Temperature selector, Scale, Threshold, Position offset
  and grid statistics, beside the imported plume in the viewport.
- `assets/screenshots/ui_primer_vdb_viewport_dark_1440x900.png` and
  `ui_primer_vdb_viewport_light_1440x900.png`: the viewport maximized to show
  the imported VDB volume.

Capture commands:

```sh
LD_LIBRARY_PATH=/tmp/vkroot/usr/lib/x86_64-linux-gnu:/tmp/vkroot/lib/x86_64-linux-gnu \
VK_ICD_FILENAMES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
VK_DRIVER_FILES=/tmp/vkroot/usr/share/vulkan/icd.d/lvp_icd.json \
XDG_DATA_HOME=/tmp/v049-shot-home \
  /tmp/openember-target/debug/openember --ui-shot \
  assets/screenshots/ui_primer_vdb_export_dark_1440x900.png \
  --size 1440x900 --view vdb-export
```

Use `--view vdb-import` or `--view vdb-viewport` for the other two views and
prefix `OPENEMBER_LIGHT=1` for the light captures.


## v0.57.0 final-tree captures (2026-12-29)

Six 1440×900 desktop captures were regenerated from the final v0.57.0 tree
with `release/openember` (openember 0.57.0) under software Vulkan (lavapipe)
with `--ui-shot --size 1440x900 --view <view>` and `OPENEMBER_LIGHT=1` for the
light theme, and viewed on 2026-12-29:

- `assets/screenshots/ui_primer_force_falloff_shape_{dark,light}_1440x900.png`
  (`--view force-falloff-shape`): Force node panel with Falloff shape cylinder.
- `assets/screenshots/ui_primer_collider_handles_{dark,light}_1440x900.png`
  (`--view collider-handles`): Collider panel and viewport gizmo with move ring
  and resize handles.
- `assets/screenshots/ui_primer_emitter_curve_tools_{dark,light}_1440x900.png`
  (`--view emitter-curve-tools`): Emitter curve editor with density and
  temperature curves and tool rows.

Three new browser captures were taken by `web/scripts/check-web.mjs` and
viewed: `web/checks/web-aov-panel-1440.png` (11-button AOV panel, Normal
selected), `web/checks/web-add-node-1440.png` (Add node dialog, 50 kinds in 13
groups) and `web/checks/web-exports-1440.png` (new export rows with a VDB
status line).
