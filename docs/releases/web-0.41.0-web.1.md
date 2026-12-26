# OpenEmber Web 0.41.0-web.1 and desktop 0.41.0 timeline work

OpenEmber Web 0.41.0-web.1 (core 0.41.0, tag `web-v0.41.0-web.1`) ships web
curve editor zoom and pan, loop-mark drag handles, a separate step / upload /
draw timing report, and the desktop changes for this turn: curve key copy/paste
with right-click entries, plain-wheel zoom, keyed Shapes: Burst parameters, and
opencodepers-ui v0.1.0 as the egui widget theme with OpenEmber tokens.
Numbers and commands: `docs/measurements/0.41.0-web.1.md`. Software GL only
for web numbers; no GPU claim.

## Web

- **Curve zoom/pan**: wheel or Ctrl+wheel zooms around the pointer, Shift+wheel
  and dragging empty plot space pan, Reset zoom restores the whole range, the
  readout shows the visible frames, keys outside the window are not drawn or
  hit-tested. Check: view 45–135 → wheel 54–126 (72 of 90) → Shift+wheel
  61.2–133.2 → drag → reset 45–135.
- **Loop drag handles**: the loop band is always shown on the timeline with a
  start and end handle above the track edges; dragging snaps to the snap step
  and is one undo step. Check: loop 60–100 → 85–100 → 85–110 → restored
  60–100, band 221 px.
- **Frame timing split**: `drawNow` times the upload submit apart from the
  draw; `renderNow` returns `frameMs`, `uploadMs`, `drawMs`. Local check at 32³
  auto quality, 10 frames: 237.9 ms/frame = 9.58 ms step + 0.14 ms upload +
  228.17 ms draw; a render with no new fields skips the upload (0 ms) and
  takes the same draw (222 ms). Earlier quiet probe: step 9.25 ms, upload
  submit 0.38 ms, draw 173.62 ms, frame 183.2 ms. The 140 ms upload+draw in
  0.40.0-web.1 was the raymarch draw: SwiftShader defers the texture work into
  the draw flush. Moving the draw off the main thread needs a worker
  OffscreenCanvas WebGL context and a rework of the probe, PNG export and clip
  readback; not done.

## Desktop

- **Curve parity, key copy/paste and menu**: plain wheel zooms around the
  pointer like the web build; `TimelineUi.curve_clip`; Ctrl+C copies the
  selected key (value, interpolation, `handle_in`, `handle_out`), Ctrl+V
  pastes at the playhead on its path (snapped, replaces a key there); the row
  menu offers Copy key and Paste at frame N next to the interpolation submenu
  with the current mark, Reset Bezier handles and Fit view; Escape closes; one
  undo step. Test: `copy_and_paste_keep_value_interpolation_and_handles`.
- **Shapes: Burst keys**: `BurstParams.weight` (default 1.0) compiles into the
  emitter weight; `burst.fuel`, `burst.heat`, `burst.weight` are keyed rows,
  applied to the compiled burst (fuel and heat also override the packet) and
  listed by `paths_for` / `current_value`. Particle Emitter keys
  `particle.fuel`, `rate`, `heat`, `weight` through `apply_particle_keys`; the
  six solver parameters match the WASM solver. Test:
  `keyed_burst_fuel_heat_and_weight_reach_the_compiled_burst`.
- **opencodepers-ui adoption**: pinned git dependency tag v0.1.0, commit
  `7e8cac6fc7a433adb739ce981c0d655e93c001e4`, `default-features = false` to keep
  OpenEmber fonts. `openember_ui::adopt` maps every opencodepers-ui token onto
  OpenEmber's Primer colour roles for dark and light, adds the OpenEmber accent
  (fill 0x1F6FEB, white text contrast 4.60:1), applies Compact metrics
  (control 26, gap 5, 140 ms motion) and widget visuals to the egui styles at
  startup and on the light/dark toggle. Surfaces changed: egui standard widget
  visuals (windows, menus, tooltips, buttons, scroll bars, text selection,
  focus ring), spacing metrics and window/menu shadows; custom-painted
  OpenEmber panels keep their colours and fonts. Tests: 3 in `adopt.rs`.

## Check

Local `node web/scripts/check-web.mjs`: 126/126 checks passed (EXIT=0). PR CI
runs the same check on the 0.41.0-web.1 build and runs the desktop tests.

## Not done

- Before/after screenshots for opencodepers-ui: this VM has no GPU, no Vulkan
  driver, no system Mesa/LLVM/EGL libraries and no root, so `--ui-shot` fails
  with "no GPU adapter was found". The CI Software-Vulkan job can run it.
- Moving the web raymarch draw off the main thread.
- Desktop unit tests were not run locally (the `openember-app` test binary link
  exceeded the 5-minute command limit); `cargo check --tests` passed and CI
  ran them.
