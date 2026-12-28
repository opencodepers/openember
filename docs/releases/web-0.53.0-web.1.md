# OpenEmber Web 0.53.0-web.1 — web render quality

Released 2026-12-28.

- WebGL 2 raymarcher: Planckian-locus blackbody, fuel-weighted emission, blue
  base band, soot extinction/albedo/emission absorption, curl-noise detail
  warp driven by velocity, sky/horizon, checker floor, fog and 4-tap volume
  shadow. WebGL 1 gets blackbody, fuel and soot.
- Render node panel: "Scene (ground and sky)" toggle using the S2
  `spectrum-Switch`; showcase default grid 48³ desktop / 24³ phone, `?res=N`
  override, cap stays 64³.
- Checks: `check-web.mjs` 141/141, `check-spectrum.mjs` pass; 1440 captures in
  `docs/measurements/web-quality-1440-{dark,light}.png`.
- Limits: CPU WebAssembly solver, 64³ cap, no HDR bloom, no accumulation, no
  supersampling.
