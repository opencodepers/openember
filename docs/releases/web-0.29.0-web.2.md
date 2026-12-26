# OpenEmber Web 0.29.0-web.2 — 2026-12-26

Tag: `web-v0.29.0-web.2` · Live app: <https://opencodepers.github.io/openember/>

CPU-path work on the browser build: fewer copies across the wasm boundary, a
cheaper pressure solve, a software-GL render profile, and measured frame times
in the status line and README. The browser still runs the CPU reference solver
in WebAssembly; no GPU solver is claimed.

## What changed

- **Wasm-side packing** — `oe_pack` packs density/temperature/fuel and velocity
  into two RGBA `f32` buffers inside `openember-web`; `web/src/wasm.js` exposes
  `packed()`, and `renderer.upload()` on WebGL 2 passes those views straight to
  `texSubImage3D`. The two per-frame JavaScript copy loops are gone.
- **Pressure solve** — `jacobi` dispatches to a relaxed or plain inner loop once
  per call instead of per cell; `prolong_add` precomputes its axis weight
  tables; the CFL check uses squared speeds with one square root per frame.
  Same arithmetic; `cargo test -p openember-core` and `-p openember-web` pass,
  plus a new 64³ multi-slab regression test (slab-local z offsets had panicked
  on the debug GPU-parity run).
- **Software-GL Auto profile** — with no hardware GPU, Auto uses 24 raymarch
  steps, one shadow tap and a half-resolution buffer (was 40 / 2 / 0.66); the
  WebGL 1 software profile uses 36 steps (was 44); playback render throttle
  260 → 60 ms.
- **Status line** — now shows Frame, time, fps, step ms, frame ms and substeps.
  `status()` exposes `renderMs` and `frameMs`; the check uses `setResolution`.
- **Checks and docs** — `check-web.mjs` runs 46 checks (fresh-frame timing at
  32³, 1.5 s playback sample, adaptive-substep per scene). Local release wasm:
  1,615,511 bytes, SHA-256
  `7dc7084f06db72338a6edfe7802b35faf3592cb22a73c05b327da9c1c186b0fd`.

## Before and after (Campfire Night, SwiftShader software GL, Auto quality)

Measured on the same machine and browser with the same loop (10–40 frames:
solve, then upload + draw with a pixel readback that forces completion):

| Measure | Before | After |
| --- | --- | --- |
| 24³ solver step | 3.8 ms | 3.4 ms |
| 24³ upload + draw | 296.6 ms | 88.8 ms |
| 24³ frame total | ~300 ms (~3.3 fps) | ~92 ms (~10.8 fps) |
| 32³ solver step | 9.5 ms | 8.5 ms |
| 32³ upload + draw | 276.0 ms | 88.2 ms |
| 32³ frame total | ~286 ms (~3.5 fps) | ~97 ms (~10.3 fps) |

In the final browser check at 32³: fresh frame 89 ms (6.9 ms solve + 82.1 ms
upload+draw); a 1.5 s playback sample read 89 ms/frame, 6.4 ms solver step,
12 fps on the software GL renderer. An earlier run of the same check read
114 ms/frame and 10 fps, so treat these as run-to-run figures on SwiftShader.

## Adaptive substeps

`fireball`, `explosion-breakdown` and `jet-afterburner` pick 2 substeps (their
preset ceiling) after 20 frames; `campfire-night`, `candle-flame`, `dusk-smoke`
and `rolling-smoke` stay at 1 because their flow speed is below the 0.5-cell
CFL limit. Substeps are reported per frame in the status line.

## Limits

- The solver is the CPU reference path in WebAssembly at 24³–64³; the wgpu GPU
  solver and multi-grid are desktop only.
- Hardware GPU, iOS Safari, Firefox and physical phones are untested. The
  software GL profile lowers render quality for speed; pick Medium/High or Low
  in the details panel to override it.
