# Look showcase renders

Phase 3 proof frames for the v0.22.0 smoke material and studio stage pass. All
eight are 1920×1080 PNG stills with no UI, rendered headlessly by
`openember-cli render` from `.ember` version 4 projects with
`--resolution 1920x1080 --samples 2`. `before` uses the phase 2 build and its
256³ render tier; `after` uses phase 3 at 256³.

![explosion-after](explosion-after.png)

| File | Scene and frame | Look |
| --- | --- | --- |
| `plume-before.png` | `look_fire` (fire plume), frame 45 | v0.22.0 phase 2, 256³ |
| `plume-after.png` | `look_fire` (fire plume), frame 45 | v0.22.0 phase 3, 256³ |
| `campfire-before.png` | `campfire_ring` (campfire), frame 40 | v0.22.0 phase 2, 256³ |
| `campfire-after.png` | `campfire_ring` (campfire), frame 40 | v0.22.0 phase 3, 256³ |
| `explosion-before.png` | `explosion_box` (explosion), frame 40 | v0.22.0 phase 2, 256³ |
| `explosion-after.png` | `explosion_box` (explosion), frame 40 | v0.22.0 phase 3, 256³ |
| `smoke-before.png` | `dusk_plume` (smoke lit from behind), frame 70 | v0.22.0 phase 2, 256³ |
| `smoke-after.png` | `dusk_plume` (smoke lit from behind), frame 70 | v0.22.0 phase 3, 256³ |

The after frames add the soot and cool clean-smoke material, 40+8 step key
light shadow with 0.45 multiple scattering, the warm-key/cool-rim studio light
rig and the saved 3/4 low camera. The campfire keeps orange detail around a
readable ring instead of one white blob; the smoke plume folds and rolls over
the dark stage.

Rendered on software Vulkan through lavapipe (`llvmpipe`, LLVM 20.1.2) on
`0zquxpm8yr`, an Intel Xeon E-2386G at 3.50 GHz with 4 vCPU, release build.
Each frame's wall time is one headless run including simulation and image
write:

| Frame | Before | After |
| --- | --- | --- |
| `look_fire` frame 45 | 223 s | 264 s |
| `campfire_ring` frame 40 | 198 s | 221 s |
| `explosion_box` frame 40 | 193 s | 221 s |
| `dusk_plume` frame 70 | 331 s | 356 s |

Timings are software Vulkan numbers, not hardware GPU frame rates.
