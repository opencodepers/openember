# OpenEmber Web 0.55.0-web.1

Date: 28 December 2026. The web bundle is rebuilt with the 0.55.0 core.

- The wasm solver is the CPU reference solver, so it carries the new
  temperature-steep burn front (`clamp((T - ignition)/0.5, 0, 4)^2`, clamped to
  0.25..4 times the base rate).
- The web fire shader and the 64^3 grid cap are unchanged from
  0.54.0-web.1; the brightest-core rolloff, stronger soot extinction and
  retuned plume were not carried into `web/src/renderer.js` in this turn.
- Existing local checks are expected to pass unchanged; the 1440 dark and
  light screenshots were not recaptured.
