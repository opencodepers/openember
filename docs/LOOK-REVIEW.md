# OpenEmber look review — 0.60.0 flame look

This page is the honest look gate. The 0.60.0 code adds a curling thin-sheet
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
