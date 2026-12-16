# Look showcase renders

Phase 4 proof frames for the v0.22.0 temporal accumulation, sharp rim, folding
and 4D detail erosion pass. All eight are 1920×1080 PNG stills with no UI,
rendered headlessly by `openember-cli render` from `.ember` version 4 projects
at 256³ with `--resolution 1920x1080 --samples 8`. `before` uses the phase 2
build and stays unchanged; `after` uses phase 4 with the default 8 accumulated
samples.

![explosion-after](explosion-after.png)

| File | Scene and frame | Look |
| --- | --- | --- |
| `plume-before.png` | `look_fire` (fire plume), frame 45 | v0.22.0 phase 2, 256³ |
| `plume-after.png` | `look_fire` (fire plume), frame 45 | v0.22.0 phase 4, 256³, 8 samples |
| `campfire-before.png` | `campfire_ring` (campfire), frame 40 | v0.22.0 phase 2, 256³ |
| `campfire-after.png` | `campfire_ring` (campfire), frame 40 | v0.22.0 phase 4, 256³, 8 samples |
| `explosion-before.png` | `explosion_box` (explosion), frame 40 | v0.22.0 phase 2, 256³ |
| `explosion-after.png` | `explosion_box` (explosion), frame 40 | v0.22.0 phase 4, 256³, 8 samples |
| `smoke-before.png` | `dusk_plume` (smoke lit from behind), frame 70 | v0.22.0 phase 2, 256³ |
| `smoke-after.png` | `dusk_plume` (smoke lit from behind), frame 70 | v0.22.0 phase 4, 256³, 8 samples |

The after frames add temporal accumulation of blue-noise and low-discrepancy
camera and light jitter in linear HDR, the narrow cool blue rim weighted by the
density gradient, the slow height-scaled shear on the curl field, and the
time-varying 4D detail noise that erodes the smoke edge and interior. The
residual grain is gone, the plume wisps tear and fold instead of standing as a
column, and the sunward thin edges carry the cool rim line. `explosion-after.png`
stays the hero.

Rendered on software Vulkan through lavapipe (`llvmpipe`, LLVM 20.1.2) on
`0zquxpm8yr`, an Intel Xeon E-2386G at 3.50 GHz with 4 vCPU, release build.
Each frame's wall time is one headless run including simulation and image
write:

| Frame | Before (phase 2) | After (phase 3, 2 samples) | After (phase 4, 8 samples) |
| --- | --- | --- | --- |
| `look_fire` frame 45 | 223 s | 264 s | 333 s |
| `campfire_ring` frame 40 | 198 s | 221 s | 317 s |
| `explosion_box` frame 40 | 193 s | 221 s | 244 s |
| `dusk_plume` frame 70 | 331 s | 356 s | 392 s |

Timings are software Vulkan numbers, not hardware GPU frame rates.
