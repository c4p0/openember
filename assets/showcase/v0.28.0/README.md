# v0.28.0 showcase renders

Fresh renders of all eight sample scenes from the OpenEmber 0.28.0 release
build on `zyurhpzrsc` (4 vCPU cloud VM, no hardware GPU), made on 22 December
2026. Every file is a 640x360 PNG written by the headless
`openember render --project assets/samples/<file>.ember --resolution 640x360 --out ... --format png`
path.

| File | Sample | Frame | Backend |
| --- | --- | --- | --- |
| `explosion-breakdown/explosion-breakdown_0040.png` | `explosion-breakdown.ember` | 40 | GPU path on Mesa lavapipe 25.2.8 software Vulkan, 1 sample, 101 s |
| `campfire-night/campfire-night_0020.png` | `campfire-night.ember` | 20 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame |
| `dusk-smoke/dusk-smoke_0030.png` | `dusk-smoke.ember` | 30 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame |
| `candle-study/candle-study_0020.png` | `candle-study.ember` | 20 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame |
| `jet-afterburner/jet-afterburner_0020.png` | `jet-afterburner.ember` | 20 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame |
| `rolling-smoke/rolling-smoke_0030.png` | `rolling-smoke.ember` | 30 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame |
| `fireball/fireball_0024.png` | `fireball.ember` | 24 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame |
| `candle-flame/candle-flame_0024.png` | `candle-flame.ember` | 24 | CPU fallback (`OPENEMBER_CPU=1`), 32³ proof frame |

The CPU fallback frames are the same proof renders the Showcase workflow
writes on main (32³, emitters, masks and colliders; no graph Force nodes and no
GPU look renderer). The explosion frame uses the GPU look path on software
Vulkan; the full 1280x720 cinematic previews for `rolling_smoke`, `fireball`
and `candle_flame` are in `assets/previews/` (v0.27.0 look, unchanged in this
release: the golden look hash `0x48a7b2e9b41e16c4` did not move).

Timings are software Vulkan / CPU fallback wall times, not hardware GPU frame
rates; no speed number is claimed for this release.
