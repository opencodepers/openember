# v0.29.0 showcase renders

Fresh renders of all eight sample scenes from the OpenEmber 0.29.0 build on
`uw5bp8rgty` (4 vCPU cloud VM, no hardware GPU), made on 25 December 2026.
Every file is a 640x360 PNG written by the headless
`openember render --project assets/samples/<file>.ember --resolution 640x360 --out ... --format png`
path with `OPENEMBER_CPU=1` (CPU fallback, 32³ proof frames).

| File | Sample | Frame | Backend | Time (debug build) |
| --- | --- | --- | --- | --- |
| `campfire-night/campfire-night_0020.png` | `campfire-night.ember` | 20 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 0.60 s |
| `dusk-smoke/dusk-smoke_0030.png` | `dusk-smoke.ember` | 30 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 0.58 s |
| `explosion-breakdown/explosion-breakdown_0040.png` | `explosion-breakdown.ember` | 40 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 1.03 s |
| `candle-study/candle-study_0020.png` | `candle-study.ember` | 20 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 0.48 s |
| `jet-afterburner/jet-afterburner_0020.png` | `jet-afterburner.ember` | 20 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 0.59 s |
| `rolling-smoke/rolling-smoke_0030.png` | `rolling-smoke.ember` | 30 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 0.55 s |
| `fireball/fireball_0024.png` | `fireball.ember` | 24 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 0.73 s |
| `candle-flame/candle-flame_0024.png` | `candle-flame.ember` | 24 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame | 0.46 s |

The CPU fallback frames are the same proof renders the Showcase workflow
writes on main (32³, emitters, masks and colliders; no graph Force nodes and no
GPU look renderer). Timings are CPU fallback wall times, not hardware GPU frame
rates; no speed number is claimed for this release. The full 1280x720 cinematic
previews for `rolling_smoke`, `fireball` and `candle_flame` are in
`assets/previews/` (look unchanged in this release: the golden look hash
`0x48a7b2e9b41e16c4` did not move).
