# Render quality (0.53.0)

Released 2026-12-28. This page lists what changed in the 0.53.0 render quality
release, the real settings, the measured numbers on this machine, the proof
images and the honest gaps that remain against EmberGen.

## 1. Resolution and defaults

- Showcase presets (Campfire Ring, Campfire Night, Candle, Bonfire, Explosion,
  Chimney, Plume) and the shipped samples now simulate at 128³ by default
  (Draft stays at 32³ so the app opens quickly).
- **Quality** is the 256³ grid size (the `Resolution::Double` entry in the
  size list was renamed from "Double" to "Quality"). The new **Scene Plume**
  preset simulates and renders at 256³.
- The grid size list shows the EmberGen-style line for every size, for example
  `128 x 128 x 128 = 2,097,152 voxels · 96.0 MB` and
  `256 x 256 x 256 = 16,777,216 voxels · 768.0 MB` (6 fields × 4 bytes = 24
  bytes a cell is the grid accounting; the app's measured solver figure is
  shown in the Performance panel).
- The shipped `.ember` samples under `assets/samples/` were updated to the new
  simulation defaults (128³, MacCormack, sub-grid curl noise).

### Real step times on this machine

Host `ca68ikfvwm`, 4 logical threads, no hardware GPU. GPU numbers are
llvmpipe (LLVM 20.1.2, 256 bits), Mesa 25.2.8 software Vulkan, so they are
software numbers and not a hardware-GPU claim. Command:
`openember-cli benchmark --grid N --runs R --steps S --json` with the flags
in the table.

| Backend / grid / settings | Runs × steps | Median ms/step | Min–max ms/step |
| --- | --- | --- | --- |
| llvmpipe 128³, old defaults (semi-Lagrangian, no sub-grid) | 3 × 2 | 319.5 | 299.3–398.1 |
| llvmpipe 128³, new defaults (MacCormack, sub-grid 0.65 / 3 cells / 3 octaves) | 4 × 3 | 419.2 | 342.0–671.6 |
| llvmpipe 256³, new defaults, `--device --allow-large` | 3 × 2 | 7514.6 | 5615.3–8588.3 |
| CPU reference solver, 4 threads, 128³ | 3 × 2 | 127.3 | 89.0–131.3 |

The 256³ llvmpipe number is software; the RTX 4090 figure the plan quotes
(12.87 ms/step at 256³) was not re-measured here because this VM has no
hardware GPU.

## 2. A finer flame

- MacCormack limited advection is the default for the showcase presets and
  samples (`mac_cormack: true` in `base_sim()` and in the samples).
- Vorticity confinement stays on (preset value, for example 3.0 for Campfire
  and 2.4 for Scene Plume).
- Seeded multi-octave curl-noise sub-grid turbulence is on by default:
  `subgrid_strength: 0.65`, `subgrid_scale: 3.0` (cells), `subgrid_octaves: 3`.
- Render-time detail pass: the primary ray march warps the sample point with
  the curl of a rotating sine vector potential, driven by the local velocity
  field, when `detail_warp > 0` (default 1.0; Scene presets use 1.2–1.5).
  `detail_warp` is a Render setting saved in `.ember`, in the Render Settings
  panel ("Fire model" group), in `render settings` and in MCP.

## 3. Shading that reads as fire

The new physical fire model is on by default (`physical_fire: true`) and runs
in the look shader (`look.wgsl`, `raymarch.wgsl`):

- **Blackbody colour** from the Planckian locus (Krystek fit for CIE 1931 xy,
  XYZ to linear sRGB, luminance normalised, gain `(K / 1200)^3.2`), mapped
  from the solver temperature between `temperature_min_k` (default 900 K) and
  `temperature_max_k` (default 3200 K).
- **Fuel-weighted emission**: the emission is weighted by the fuel reaction
  front (`fuel_burn_rate`, default 3.0) so the flame front is where fuel
  burns, and the core rolls off with a luminance-preserving shoulder instead
  of clipping to a white-orange blob.
- **Blue reaction band**: a Gaussian band at `blue_temperature` (default 0.9
  solver temperature) with strength `blue_emission` (default 0.9, scene
  presets 1.2) adds blue light where fuel is still burning, for a blue base.
- **Soot**: `soot_density` (default 1.6) adds extinction to the smoke and
  darkens the albedo; `soot_emission` (default 0.65) absorbs emitted light
  through the soot, so dark smoke occludes flame and light.
- **Self-shadow and scattering**: the soft directional shadow march and the
  existing scattering/phase terms now use a 4-step near + 2-step far budget in
  the physical fire mode so the viewport stays usable, and the existing
  Phase/Scatter/Anisotropy/Multiple scattering rows are unchanged.

All of these are real RenderParams fields (serde defaults keep old `.ember`
files loading with the new defaults): `physical_fire`, `fuel_burn_rate`,
`soot_density`, `soot_emission`, `blue_emission`, `blue_temperature`,
`temperature_min_k`, `temperature_max_k`, `detail_warp`. They are available
in the `.ember` file, the Render Settings panel ("Fire model"), the CLI
`render settings` / `render` / `set` keys and the MCP `render settings` tool.

## 3b. A real render scene

- **Checker ground plane** with a horizon, sky gradient and fog, tuned by
  `scene_on`, `scene_checker`, `scene_ground_size`, `scene_ground_a`,
  `scene_ground_b`, `scene_horizon`, `scene_fog` and `scene_sun`.
- The directional **sun** uses the key light direction and the existing
  shadow map for a contact shadow on the floor, plus the volume shadow march
  for the smoke shadow it casts. The floor is a ground shadow catcher.
- Camera has field of view (`camera_fov`) and the existing yaw/pitch/radius
  controls; all scene and camera rows are in the `.ember` file, the Render
  Settings panel ("Scene" group), the CLI and MCP.
- **Scene presets**: `scene_campfire` ("Scene Campfire", 128³) and
  `scene_plume` ("Scene Plume", 256³ Quality) in the preset catalogue and
  `GRAPH_PRESET_NAMES` (now 68 graph presets, 66 catalogue entries).
- The web viewport draws the same ground plane and sky gradient.

## 4. Image quality

- Stills accumulate `--samples N` jittered samples (default 8; the Render
  node's `render_samples` is 32 in the Scene presets).
- `--ssaa N` (Render node `supersample`, default 2, clamp 1..4) renders PNG
  stills at N × the output size and box-filters them down.
- `--detail F` (0.25..4.0, default 1.0) scales the ray-march step budget; the
  proof renders used 0.6 on software Vulkan.
- ACES Filmic tone map is the default for the Scene presets with exposure that
  does not clip the flame, HDR bloom at threshold 1.0 and gamma 2.2.
- Interactive (viewport) vs final still: the viewport march keeps its
  interactive budget; a final still adds jittered accumulation, supersampling
  and the full step budget. Render times are reported per still below.

### Proof renders (same camera, same frame 30, 640×360, 8 samples, 128³ sim)

Command: `openember-cli render --project <file> --frame 30 --resolution
640x360 --samples 8 --ssaa 1 --res 128 --detail 0.6` on llvmpipe.

| Image | Project | Total | Frame render |
| --- | --- | --- | --- |
| `docs/measurements/render-quality-before-campfire-night-f30.png` | `assets/samples/campfire-night.ember` at v0.51.0 (old shader: soft puffs on black) | 94.9 s | 15.2 s |
| `docs/measurements/render-quality-after-campfire-night-f30.png` | same sample at v0.53.0 (checker floor, sky, physical fire) | 19.8 s warm (136.5 s first run after a rebuild while llvmpipe compiled pipelines) | 2.8 s (121.8 s first run) |
| `docs/measurements/render-quality-scene-campfire-f30.png` | Campfire Night with the "Scene Campfire" render settings (scene on, exposure 1.0, emission 0.8, pitch 10°, yaw 34°) | 15.6 s | 1.3 s |
| `docs/measurements/render-quality-after-candle-flame-f30.png` | `assets/samples/candle-flame.ember` | 17.1 s | 1.5 s |
| `docs/measurements/render-quality-after-dusk-smoke-f30.png` | `assets/samples/dusk-smoke.ember` | 15.7 s | 1.3 s |

The "before" image was rendered from the unmodified v0.51.0 tree with the old
binary, same camera and frame. The 256³ Quality preset was defined and its
step time measured, but no 256³ proof still was rendered on this VM.

## 5. Web viewport

- `web/src/renderer.js`: Planckian-locus blackbody colour, fuel-weighted
  emission, blue base band, soot extinction/albedo/emission absorption,
  analytic curl-noise detail warp driven by velocity, and a sky/horizon,
  checker floor, fog and 4-tap volume shadow; WebGL 1 gets the blackbody,
  fuel and soot parts.
- `web/src/app.js`: "Scene (ground and sky)" toggle in the Render node panel
  (same S2 components and tokens), showcase default grid 48³ on desktop and
  24³ on phone, `?res=N` override, and the web cap stays 64³.
- `web/README.md` states the limits. Measured: `node web/scripts/check-web.mjs`
  passes 141/141 checks; `node web/scripts/check-spectrum.mjs` passes the S2
  spot check; software-GL draw at 32³ fell from 279.5 ms to about 117 ms per
  frame.
- 1440 captures: `docs/measurements/web-quality-1440-dark.png` and
  `docs/measurements/web-quality-1440-light.png`.
- What the web cannot match: 128³–768³ GPU solver, Kutta/MacCormack
  simulation at the desktop resolution, HDR bloom, temporal accumulation and
  supersampling. The web simulation runs in WebAssembly on the CPU and the
  raymarcher is capped at 64³.

## 6. Against the EmberGen reference

What now matches the EmberGen shot in words: fire that rises from the ground
in a lit 3D scene with a checker floor and a sky behind it; a blackbody
orange-to-yellow flame colour with a blue band at the burning base; dark
smoke that occludes light with soot absorption and casts a soft shadow on the
floor; higher-order advection and curl-noise sub-grid turbulence on by
default; a 256³ Quality preset.

What still differs: the EmberGen reference is a 288³ Kutta fourth-order
combustion simulation with flame tongues and a razor-sharp turbulent plume.
OpenEmber at 128³ on this software GPU still shows large soft puffs for the
Campfire sample, because the sample's emitters are eight round fuel puffs and
the 128³ grid cannot resolve thin flame sheets; the render-time curl detail
warp adds wisps but cannot invent shape that the simulation did not resolve.
EmberGen's interactive GPU solver, 288³+ default grids, Kutta fourth-order
advection, true combustion chemistry and hardware GPU speed are not matched
here; no hardware-GPU render or timing was measured on this VM.

## 7. Not tested

- No hardware GPU (all GPU numbers are llvmpipe software Vulkan).
- No macOS, no Windows, no real phones (the phone viewport check is a 390 px
  headless browser viewport).
- No Houdini run (unchanged open item).


## 0.54.0 addendum - shape, sharpness, three tones

- **Ring shape**: `ShapeKind::Ring` (see `docs/EMITTERS.md`). Noise: 1-4
  octaves of seeded value noise at `local / (cell * ring_noise_scale)`,
  drifting up y at `0.9 / (cell * ring_noise_scale)` per second; tears fuel
  rate (gap below noise 0.30, tongue above 0.78 scaled by `ring_noise`),
  scales injection speed and adds a sideways lean.
- **Adaptive primary step** (physical fire on): one extra density probe ahead
  along the ray; empty space (`raw + ahead < 0.0015`) steps 4x base
  (ADAPTIVE_MAX_STEP = 4), steep sheets down to 0.30x, smooth dense gas up to
  1.5x; loop budget 3x the base sample count.
- **Still pipeline**: 1280x720, `--samples 8` (128^3) or `6` (256^3),
  `--ssaa 1`, `--detail 1.0`. Accumulation is 1:1 into the linear HDR history
  with a fixed camera (no resampling, no reprojection needed, no blur pass),
  tone-mapped once; no bilateral or upscale pass.
- **Look**: blackbody 900-3800 K over temperature 0..4, Planck brightness
  normalised at `temperature_max_k`, glow gate `smoothstep(0.12, 0.50,
  temperature/4)`, soot 0..1 peaking where burnt gas cools, blue band at
  `blue_temperature` +/- 0.6. Scene presets: exposure 1.15, emission 2.8, soot
  density 2.0, soot emission 0.7, blue emission 2.6, blue temperature 1.2,
  fuel burn rate 3.2, detail warp 1.6, bloom 0.22 at threshold 1.2.
- **Measured sharpness** (top 1% luminance gradient, mean, levels per 1% of
  image width): old ray settings 134.1 (640x360, detail 0.6) -> 128^3 new 144.4
  -> 256^3 new 223.9; max 379.6 -> 409.8 -> 833.9. v0.53.0 still (old 8-puff
  preset, 640x360): 199.2 mean, 392.8 max.
- **Proof files**: `docs/measurements/proof-campfire-ring-128-f30.png`,
  `proof-campfire-ring-256-f30.png`, `proof-scene-plume-128-f30.png`,
  `proof-scene-plume-256-f30.png`, `proof-sharpness-old-f30.png`,
  `proof-comparison-sheet.png`. Camera: yaw 34 deg, pitch 8 deg, radius 2.0 m,
  target [0, -0.45, 0], fov 28 deg (campfire); yaw 32 deg, pitch 8 deg, radius
  2.2 m, target [0, -0.35, 0] (plume); frame 30.
- **Not achieved**: visible dark smoke column occluding the sky, white-yellow
  (not cream) core, razor-thin flame sheets at 128^3; see
  `docs/releases/v0.54.0.md`.

## v0.58.0: reaction-sheet term, sky band fix and yellow-white core

- **Reaction-sheet term**: `SimParams.reaction_sheet` (default 0) adds a
  Gaussian burn-rate term centred at `ignition_temperature + 0.75` with width
  `sheet_thickness` (default 0.25, clamped 0.02..2.0) in CPU `combust` and GPU
  `burn_rate`; zero keeps the old hashes.
- **Sky**: the horizon band uses `look.scene_b.w` (horizon softness) instead
  of checker contrast, so `background_top` / `background_bottom` show.
- **Core**: hot gate `vec3(2.5, 1.95, 0.95) * gate`; p99 core RGB 236, 220, 175
  at 128³ and 229, 227, 188 at 256³, 0 / 0 clipped pixels.
- **Smoke**: presets use `smoke_coloring`, dark `smoke_colour`
  `[0.12, 0.13, 0.16]`, `soot_density 10.0`, `smoke_density_scale 1.6`, zero
  smoke dissipation and emitter `soot 0.60`; density AOV at frame 30 differs from the empty-sky
  background in 43.8% of upper-frame pixels.
- **Measured sharpness**: edge gradient 164.1 (128³) and 229.5
  (256³) levels per 1% width (v0.54.0: 144.4 / 223.9), max 448.5 /
  650.7.
- **Proof files**: `docs/measurements/v0.58.0-proof-128-f30.png`,
  `v0.58.0-proof-256-f30.png`, `v0.58.0-density-128-f30.png`,
  `v0.58.0-comparison-sheet.png`, `v0.58.0-metrics.json`. Camera: yaw 34,
  pitch 12, radius 2.57 m, target [0, -0.35, 0], fov 28; frame 30.
- **Not achieved**: razor-thin curling sheets, a tall smoke stack to the top
  of frame; hardware-GPU timings stay open. See `docs/releases/v0.58.0.md`.

## v0.59.0: fast projection, multigrid correction and the column preset

- **Fast projection**: `fast_projection` (default false) + `pressure_tolerance`
  (default 0.05): warm-started single-level fine-level Jacobi with early exit
  at the residual tolerance on CPU and GPU fast paths (v0.64 GPU residual
  readback: 128³ software-Vulkan fast step median 1727.7 ms with tolerance
  stopping after one sweep vs 2168.7 ms for the eight-sweep budget; CPU 73.5
  vs 78.3 ms). Old V-cycle kept when off. Issue #60 odd-sweep copy-back fixed.
  Issue #61: restricted residual `(applied + rhs) * 4`, open-top prolongation
  weight 0.75, GPU coarse-first at 256³ and above.
- **Convergence (CPU 128³ 4 threads)**: residual 3.16e-2 (1 cycle), 2.36e-3
  (4), 8.54e-4 (8). Whole-step same-run timing 128³ 1/2/4 threads: 160.6 /
  113.4 / 86.9 ms fast vs 173.4 / 135.5 / 95.5 ms V-cycle; 256³: 1343.4 /
  777.0 / 721.9 ms vs 1473.8 / 902.7 / 719.6 ms. Bench
  `docs/benchmarks/v0.59.0.{json,md}` (llvmpipe, no hardware GPU).
- **Campfire sharpness**: v0.58.0 tune unchanged; a thinner reaction-sheet
  variant measured edge mean 116.0 (bright) / 91.9 (preset) vs 164.1 at 128³,
  so it was rejected and no win is claimed. Edge mean 164.1 (128³), 229.5
  (256³); core p99 236, 220, 175 / 229, 227, 188; 0 clipped pixels.
- **New `scene_column` preset (64³)**: dense cylinder column to the top edge;
  beauty `docs/measurements/v0.59.0-column-f30.png` (edge mean 85.2, max 166.0,
  p99 core 190, 170, 135, 0 clips); density AOV
  `docs/measurements/v0.59.0-column-density-f30.png`: 9.6% of upper-65% pixels
  and 7.4% of top-15% pixels differ from empty sky by more than 12/255. Stem
  straight to slightly leaning; a clear bend is not achieved.
- **Proof files**: `docs/measurements/v0.59.0-proof-128-f30.png`,
  `v0.59.0-proof-256-f30.png`, `v0.59.0-column-f30.png`,
  `v0.59.0-column-density-f30.png`, `v0.59.0-comparison-sheet.png`,
  `v0.59.0-metrics.json`. Still not achieved: razor-thin curling sheets, a
  clearly bending column stem, hardware-GPU timings. See
  `docs/releases/v0.59.0.md`.


## 0.60.0 flame look

`smoke_fire_split` (0..1, default 0) packs into the unused `smoke_c.w` lane
of the look uniform. In the physical-fire raymarch, hot cells (temperature
smoothstep 1.35..2.35) reduce absorption by up to 85% and gain up to 3.2x before the highlight shoulder
emission; cooler smoke keeps full absorption, so the flame core stays bright
under a dark rolling smoke body. The default 0 leaves the old image unchanged.
The sheet solver adds `flame_curl` (0..8, 1/s) and `flame_tear` (0..50, 1/s);
`scene_column` uses curl 3.2, tear 6.0, lean 14 degrees and split 0.9. This VM
has no Vulkan runtime, so no 0.60.0 still or gradient number was measured;
`docs/LOOK-REVIEW.md` carries the baseline proofs and the open items.


## 0.67.0: real 0.60.0 proof stills (curl/tear on and off)

First real rendered evidence for the 0.60.0 thin-sheet controls and split.
Eight headless-CLI frame-30 stills at 128³ and 256³ for `scene_campfire` and
`scene_column`, curl/tear off (0/0) and on (3.2/6.0), 640x360, 1 sample, SSAA
1, detail 1.0, CPU reference solver + GPU renderer on llvmpipe software Vulkan
(LLVM 17.0.6, Mesa 24.0.5, no hardware GPU), host `pfwjag8orq`. All eight used
`adaptive_substeps = false, substeps = 2` (deviation from the adaptive preset
default), because 256³ adaptive stills were not practical on this shared
4-vCPU host. Files: `docs/measurements/v0.67.0-{campfire,column}-{on,off}-{128,256}-f30.png`.

- Curl/tear off: campfire edge mean 172.67 (128³) / 245.85 (256³), max 487.84
  / 587.46, core p99 229,214,169 / 246,235,200, 29856 / 49356 fire pixels,
  median horizontal fire run 26 / 52 px, fire-vs-smoke luminance gap 87.36 /
  111.06 levels, 0 clipped pixels. Column off: edge mean 96.19 / 141.85, max
  198.77 / 336.47, core p99 207,190,151 / 211,193,154, 30121 / 29090 fire
  pixels, median run 32 / 24 px, gap 64.14 / 72.07, 0 clips.
- Curl/tear on: the sheet quenches. Campfire on has 0 fire pixels at both
  resolutions, edge mean 26.26 / 36.91; column on has 0 / 527 fire pixels,
  edge mean 82.26 / 80.27, core p99 0,0,0 at 128³ and 175,150,128 at 256³.
  The `flame_tear` 6/s shear threshold removes the reaction sheet in these
  flames; the 0.60.0 `scene_column` default therefore renders as unlit smoke.
  Tuning tear down against the 288³ reference stays open.
- What still looks wrong: rounded soft flame blobs, no razor-thin curling
  sheets; column stem is straight with a blunt mushroom cap; faint reddish-grey
  smoke on the on images; no tall dark rolling smoke stack (upper-band
  silhouette only 1-5%); coarse 640x360 one-sample dither. Details and the full
  table are in `docs/LOOK-REVIEW.md`; raw metrics are in
  `docs/benchmarks/v0.67.0.json`.
