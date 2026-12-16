# Look showcase renders

Phase 5 final proof frames for the v0.22.0 look. All eight are 1920×1080 PNG
stills with no UI, rendered headlessly by `openember-cli render` from `.ember`
version 4 projects at 256³ with `--resolution 1920x1080 --samples 8`. Each pair
uses the same scene, frame and saved 3/4 low 44 mm camera: `before` sets
`grade: "legacy"` on the Render node (the old shading path, no staged rim or
detail erosion), and `after` uses the tuned default look.

![explosion-after](explosion-after.png)

| File | Scene and frame | Look |
| --- | --- | --- |
| `plume-before.png` | `look_fire` (fire plume), frame 45 | legacy grade, 256³, 8 samples |
| `plume-after.png` | `look_fire` (fire plume), frame 45 | tuned default look, 256³, 8 samples |
| `campfire-before.png` | `campfire_ring` (campfire), frame 40 | legacy grade, 256³, 8 samples |
| `campfire-after.png` | `campfire_ring` (campfire), frame 40 | tuned default look, 256³, 8 samples |
| `explosion-before.png` | `explosion_box` (explosion), frame 40 | legacy grade, 256³, 8 samples |
| `explosion-after.png` | `explosion_box` (explosion), frame 40 | tuned default look, 256³, 8 samples |
| `smoke-before.png` | `dusk_plume` (smoke lit from behind), frame 70 | legacy grade, 256³, 8 samples |
| `smoke-after.png` | `dusk_plume` (smoke lit from behind), frame 70 | tuned default look, 256³, 8 samples |

The after frames use the final tuned defaults: a wider and stronger cool blue
rim lobe weighted by the sunward gradient on thin edges, lower campfire
exposure with a wavy thin torus wall, stronger height-scaled curl shear for
folding, and a lower 4D detail noise scale with stronger edge erosion. Temporary
accumulation, the 3000 K warm key and 8000 K rim, dark studio ground, gradient
backdrop and saved camera are shared with the phase 4 pass. `explosion-after.png`
stays the hero.

Rendered on software Vulkan through lavapipe (`llvmpipe`, LLVM 20.1.2) on
`0zquxpm8yr`, an Intel Xeon E-2386G at 3.50 GHz with 4 vCPU, release build.
Each frame's wall time is one headless run including simulation and image
write:

| Frame | Before (legacy, 8 samples) | After (tuned, 8 samples) |
| --- | --- | --- |
| `look_fire` frame 45 | 226 s | 250 s |
| `campfire_ring` frame 40 | 228 s | 225 s |
| `explosion_box` frame 40 | 207 s | 205 s |
| `dusk_plume` frame 70 | 316 s | 344 s |

Timings are software Vulkan numbers, not hardware GPU frame rates.
