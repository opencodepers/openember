# OpenEmber Web 0.54.0-web.1 - ring shape and three-tone fire

Released 2026-12-28.

- Shape panel: `Ring` is a first-class shape kind with Inner radius, Band
  width, Thickness, Ring noise and Noise cells rows (the solver runs the same
  Rust `ring_modulation` through wasm, so the ring tears into tongues).
- WebGL 2 and WebGL 1 fire shading: 900-3800 K Planckian range mapped from
  temperature 0..4, glow gate `smoothstep(0.12, 0.50, temp/4)`, cooling-soot
  formula (0..1, strongest where burnt gas cools, reduced in the hot core),
  blue band at temperature 1.2 +/- 0.6 with strength 1.6, soot absorption.
- 1440 dark and light captures: `docs/measurements/web-quality-1440-dark.png`,
  `web-quality-1440-light.png`.
- Limits at the 64^3 cap: tongues smaller than about 3 cm cannot be resolved,
  there is one emitter and one material, no MacCormack advection, no sub-grid
  curl and no adaptive ray step; the three-tone range is visible but coarse.
