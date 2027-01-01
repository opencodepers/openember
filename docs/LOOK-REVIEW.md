# OpenEmber look review — 0.67.0 proof stills (0.60.0 flame look)


These are the real frame-30 stills for the 0.60.0 thin-sheet flame work,
rendered for 0.67.0 on the headless CLI (`OPENEMBER_CPU_SIM=1`, CPU reference
solver; GPU renderer on llvmpipe software Vulkan, LLVM 17.0.6, Mesa 24.0.5, no
hardware GPU) on host `pfwjag8orq` (Ubuntu 24.04.5, Intel Xeon E-2386G, 4
vCPU, 15 GiB RAM). All are 640x360, 1 sample, SSAA 1, detail 1.0. To fit the
shared VM time budget, every proof project used `adaptive_substeps = false,
substeps = 2` (preset default is adaptive, max 8); this is a deviation from the
preset default, and the resolution/sample count is lower than the v0.58/v0.59
proofs. On 256³ curl/tear on, the target `flame_curl = 3.2, flame_tear = 6.0`
is the `scene_column` preset default and the 0.60.0 default range top; the
campfire preset ships curl/tear 0, so "on" sets the same 3.2/6.0 by hand.

## 0.67.0 render table (curl/tear on and off)

| Scene | Curl/tear | 128³ | 256³ |
| --- | --- | --- | --- |
| `scene_campfire` | off (0 / 0) | ![campfire off 128](measurements/v0.67.0-campfire-off-128-f30.png) | ![campfire off 256](measurements/v0.67.0-campfire-off-256-f30.png) |
| `scene_campfire` | on (3.2 / 6.0) | ![campfire on 128](measurements/v0.67.0-campfire-on-128-f30.png) | ![campfire on 256](measurements/v0.67.0-campfire-on-256-f30.png) |
| `scene_column` | off (0 / 0) | ![column off 128](measurements/v0.67.0-column-off-128-f30.png) | ![column off 256](measurements/v0.67.0-column-off-256-f30.png) |
| `scene_column` | on (3.2 / 6.0) | ![column on 128](measurements/v0.67.0-column-on-128-f30.png) | ![column on 256](measurements/v0.67.0-column-on-256-f30.png) |

## Measured numbers (`tools/still_metrics.py`)

Fire pixel = `r > 110 and r >= b`. "Sheet thickness" is the median contiguous
horizontal fire run in pixels (p90 in brackets) at 640x360, not a world-space
sheet thickness; a zero run means no fire pixels. Edge gradient is levels per
1% image width. Smoke/fire separation is mean fire luminance minus mean
non-fire silhouette luminance in the upper 65% of the frame (silhouette = any
channel differs from the row-edge sky by more than 12 levels), in 0-255 levels.
Full values are in `docs/benchmarks/v0.67.0.json`.

| Scene | Res | Curl/tear | Edge mean / max | Core p99 RGB | Fire px | Sheet thickness h px (med, p90) | v med | Fire vs smoke gap | Silhouette frac |
| --- | --- | --- | --- | --- | ---: | --- | ---: | ---: | ---: |
| campfire | 128³ | off | 172.67 / 487.84 | 229, 214, 169 | 29856 | 26, 108 | 27 | 87.36 | 0.01 |
| campfire | 256³ | off | 245.85 / 587.46 | 246, 235, 200 | 49356 | 52, 315 | 98 | 111.06 | 0.00 |
| campfire | 128³ | on | 26.26 / 55.65 | 0, 0, 0 | 0 | 0, 0 | 0 | n/a (no fire) | 0.01 |
| campfire | 256³ | on | 36.91 / 129.11 | 0, 0, 0 | 0 | 0, 0 | 0 | n/a (no fire) | 0.02 |
| column | 128³ | off | 96.19 / 198.77 | 207, 190, 151 | 30121 | 32, 177 | 27 | 64.14 | 0.05 |
| column | 256³ | off | 141.85 / 336.47 | 211, 193, 154 | 29090 | 24, 127 | 29 | 72.07 | 0.04 |
| column | 128³ | on | 82.26 / 176.50 | 0, 0, 0 | 0 | 0, 0 | 0 | n/a (no fire) | 0.04 |
| column | 256³ | on | 80.27 / 234.02 | 175, 150, 128 | 527 | 10, 39 | 11 | 47.07 | 0.03 |

No image had clipped pixels (0 at 254+ in all eight).

## What the images show and what still looks wrong

- **Curl/tear on (3.2 / 6.0) quenches both scenes.** Campfire on is nearly
  black smoke with no fire pixels at 128³ or 256³ (`fire_px` 0, edge mean
  26.26 / 36.91). Column on keeps a thin grey-purple smoke stem with 527 dim
  fire pixels at 256³ and none at 128³, against 29090 fire pixels with tear
  off. The `flame_tear` shear threshold (6/s) removes the reaction sheet in
  these buoyant flames, so the 0.60.0 `scene_column` preset default (curl 3.2,
  tear 6.0) currently renders as unlit smoke, not a brighter or tearing flame.
  This is the main visual defect found by the proofs; tuning `flame_tear`
  downward against the EmberGen 288³ reference is still needed before calling
  the look a win.
- **Curl/tear off looks like the 0.59.0 campfire look, brighter at 256³**:
  rounded cream-white flame tongues, edge mean 172.67 (128³) to 245.85
  (256³), core p99 229,214,169 / 246,235,200, 2.3x to 2.5x the soft smoke
  thickness of the on images. It is still a soft blob, not a razor-thin
  curling sheet; the 256³ fire body is wider and fills more of the lower frame
  than 128³ (horizontal median run 52 vs 26 px).
- **Column off** is a thin vertical bright stem with a mushroom-like top that
  fills the top edge. The stem is straight, not a clear lean; the top cap is
  blunt and smooth, and the 128³ and 256³ views are similar. Noise speckle is
  visible on the column-on smoke at 256³ (dither dots on the grey body).
- **Smoke/fire separation** is measurable where both exist (gap 64-111
  levels), but on the on images the silhouette is faint, reddish-grey smoke
  against a blue-grey sky (mean silhouette RGB about 76, 65, 75 at column on
  256³), so the split does not create a bright hot core when the sheet itself
  is quenched. There is no dark rolling smoke stack above these flames at
  either resolution; the upper-frame silhouette is only 1-5%.
- **Resolution and sample limits**: 640x360 and 1 sample hide fine detail and
  add coarse dither; these stills are evidence of gross look and on/off
  behavior, not a final beauty pass. Hardware-GPU renders at 1280x720+ with the
  canonical adaptive substeps remain open for Cudic.


## Earlier 0.60.0 note (superseded by the 0.61.0 proofs above)

This page was the honest look gate. The 0.60.0 code adds a curling thin-sheet
solver, a leaning emitter path and a smoke/fire emissive-absorption split, but
this VM has no Vulkan/display runtime, so **no 0.60.0 still was rendered here**.
The side-by-side images below are the last rendered proofs (v0.59.0) and must
be replaced on a GPU machine with fresh 0.60.0 stills before claiming a visual
win.

## Side-by-side at 128³ and 256³

| 128³ | 256³ |
| --- | --- |
| ![v0.59.0 128³ frame 30](measurements/v0.59.0-proof-128-f30.png) | ![v0.59.0 256³ frame 30](measurements/v0.59.0-proof-256-f30.png) |

Column preset (64³, density and beauty AOVs):

| Beauty | Density AOV |
| --- | --- |
| ![v0.59.0 column beauty](measurements/v0.59.0-column-f30.png) | ![v0.59.0 column density](measurements/v0.59.0-column-density-f30.png) |

## What still falls short of EmberGen 288³

- EmberGen's 288³ Kutta solver resolves fine curling sheets and tear edges at
  a scale our 128³/256³ CPU path still smears into rounded tongues.
- EmberGen runs interactively on a hardware GPU; our measured numbers are CPU
  or llvmpipe software Vulkan only.
- The new 0.60.0 sheet controls and split are wired and tested in code, but
  their visual result is unverified until a GPU render is taken.
- Smoke above the flame still needs a by-eye check for rolling structure; the
  density AOV from 0.59.0 shows smoke reaching the top, not a rolling vortex.

## Next look steps

1. Render `scene_column` and `scene_campfire` at 128³ and 256³ on a hardware
   GPU, then replace the table images above and record pixel/gradient numbers.
2. Tune `flame_curl` / `flame_tear` against the 288³ reference side by side;
   prefer a visibly sharper tearing edge, not just a higher gradient mean.
3. Render a side-by-side split on/off pair to verify the smoke-fire split
   visually and keep the default at 0.
4. Check WebGL preview parity for the split and curl rows on a real browser
   and phone, and run the Houdini round trip from `docs/houdini/README.md`.
