# Look showcase renders

Proof frames for the v0.23.0 look polish. All eight are 1920×1080 PNG stills
with no UI, rendered headlessly from `.ember` version 4 projects at 256³ with
`--resolution 1920x1080 --samples 8`. Each pair uses the same scene, frame and
saved 3/4 low 44 mm camera: `before` sets `grade: "legacy"` on the Render node
(the old shading path, no staged rim or detail erosion) and is kept untouched
from v0.21; `after` uses the tuned default look.

![explosion-after](explosion-after.png)

| File | Scene and frame | Look |
| --- | --- | --- |
| `plume-before.png` | `look_fire` (fire plume), frame 45 | legacy grade, 256³, 8 samples |
| `plume-after.png` | `look_fire` (fire plume), frame 45 | tuned 0.23.0 look, 256³, 8 samples |
| `campfire-before.png` | `campfire_ring` (campfire), frame 40 | legacy grade, 256³, 8 samples |
| `campfire-after.png` | `campfire_ring` (campfire), frame 40 | tuned 0.23.0 look, 256³, 8 samples |
| `explosion-before.png` | `explosion_box` (explosion), frame 40 | legacy grade, 256³, 8 samples |
| `explosion-after.png` | `explosion_box` (explosion), frame 40 | tuned 0.23.0 look, 256³, 8 samples |
| `smoke-before.png` | `dusk_plume` (smoke lit from behind), frame 70 | legacy grade, 256³, 8 samples |
| `smoke-after.png` | `dusk_plume` (smoke lit from behind), frame 70 | tuned 0.23.0 look, 256³, 8 samples |

The four `after` frames were re-rendered for 0.23.0. The look shader caps the
hot blackbody colour at 1950 K and rolls emission off above a 1.2 peak, so
plume and explosion cores stay golden instead of clipping to white. The cool
blue rim is now gated by optical depth along the rim light and a blue-biased
8000 K tint, and `dusk_plume` puts the key behind the smoke so the rim reads as
a blue edge over a grey-brown body. `campfire_ring` is eight inward-leaning
noisy flame sources on a 0.40 m ring with a dark middle instead of a torus wall.
Temporal accumulation, the 3000 K warm key and 8000 K rim, dark studio ground,
gradient backdrop and saved camera are shared with the v0.22.0 stage.
`explosion-after.png` stays the hero.

Rendered on software Vulkan through lavapipe (`llvmpipe`, LLVM 20.1.2) on
`0zquxpm8yr`, an Intel Xeon E-2386G at 3.50 GHz with 4 vCPU, release build.
Each frame's wall time is one headless run including simulation and image
write:

| Frame | Before (legacy, 8 samples) | v0.22.0 after | v0.23.0 after |
| --- | --- | --- | --- |
| `look_fire` frame 45 | 226 s | 250 s | 262 s |
| `campfire_ring` frame 40 | 228 s | 225 s | 276 s |
| `explosion_box` frame 40 | 207 s | 205 s | 257 s |
| `dusk_plume` frame 70 | 316 s | 344 s | 430 s |

Timings are software Vulkan numbers, not hardware GPU frame rates. The
`before` frames are the kept v0.21 legacy frames and were not re-rendered.
