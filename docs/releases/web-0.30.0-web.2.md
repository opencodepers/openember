# OpenEmber Web 0.30.0-web.2

Release date: 2026-12-26. Tag: `web-v0.30.0-web.2`.
Live: <https://opencodepers.github.io/openember/>

Desktop crate versions are unchanged. The CPU reference solver still runs on
the CPU in WebAssembly; no GPU solver is claimed. This release brings the
desktop CPU path's particle sprites into the browser.

## Added

- **CPU particle sprite sampling in `openember-web`:**
  `oe_sprites(time)` returns a sprite count and fills a shared buffer with 11
  `f32` values per sprite (`x, y, z, radius, opacity, blend, roundness,
  sharpness, r, g, b`); `oe_sprites_ptr` / `oe_sprites_len` expose it.
  `Engine::sprites` calls `openember_graph::sample::sprite_puffs_with_scene`
  — the same CPU puff flight the desktop viewport and export use — for every
  Particle Emitter, using the compiled project's forces, colliders, masks and
  emitter samples. Point emitters use the small crisp-dot radius rule.
- **WebGL 2 sprite pass (`web/src/renderer.js`):** instanced camera-facing
  quads with a radial falloff (roundness/sharpness), colour from colour over
  life × brightness, exposure/gamma approximation, and the three blend modes
  (0 translucent, 1 additive, 2 translucent additive) via premultiplied
  output. Drawn after the volume pass. WebGL 1 does not draw the sprite pass.
- **Preset `particle-sparks`:** a project wrapper around the repo's particle
  example (`assets/examples/particle-sparks.ember`, built from
  `assets/examples/particles.ember`): one Particle Emitter and one Force node.
  The web build now ships 9 presets.
- **Debug API:** `window.__openember.spritesAt(time)` and
  `status().sprites` (last frame's drawn sprite count).
- **Browser check:** 48/48 checks. New checks load `particle-sparks`, sample
  sprites at 0.5 s, 1.5 s and 2.5 s, assert finite values, positive radius and
  motion over time, and assert the WebGL 2 frame drew sprites and pixels. New
  screenshot `desktop-particles-1440.png`.
- Local release wasm: 1,702,608 bytes, SHA-256
  `d3fdadd07d99ae0fbd6dc9878942b429f58abbf8ea92542566b69d171adb152c`.

## Measured in the check (headless Chromium, SwiftShader software GL, 32³)

- Particle Sparks at 0.5 s / 1.5 s / 2.5 s: 480 / 400 / 360 sprites; first
  sprite radius 0.1200 m; sprite positions change with time.
- One rendered frame with the sprite pass: 423 sprites drawn, 147 bright
  pixels, frame mean 16.88; solver step 19.1 ms, render 2.4 ms on software GL.
  The CPU puff sampling for this scene is fast enough to run every draw: no
  frame-time regression was measured (render 2.4 ms includes the existing
  volume pass; the previous software-GL frame was ~90–140 ms dominated by
  raymarching).

## What is honest about the sprite pass

- It uses the desktop CPU flight and forces, but the card shader is simpler
  than the desktop sprite render pass: radial falloff, approximate tone map,
  no depth occlusion against the volume, no lighting/shadow terms.
- Graph Force nodes now shape particle sprites; they are still skipped by the
  volume solver, as in the desktop CPU fallback.
- No GPU solver, no hardware GPU measurement, and the check runs with
  SwiftShader only.
