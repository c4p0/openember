# Look showcase renders

Phase 2 proof frames for the v0.22.0 shape and turbulence pass. All eight are
1920×1080 PNG stills with no UI, rendered headlessly by `openember-cli render`
from `.ember` version 4 projects. `before` uses the clean v0.21.0 git tree and
its 64³ preset grid. `after` uses the phase 2 working tree at the new 256³
render tier.

![plume-after](plume-after.png)

| File | Scene and frame | Look |
| --- | --- | --- |
| `plume-before.png` | `look_fire` (fire plume), frame 45 | v0.21.0, 64³ |
| `plume-after.png` | `look_fire` (fire plume), frame 45 | v0.22.0 phase 2, 256³ |
| `campfire-before.png` | `campfire_ring` (campfire), frame 40 | v0.21.0, 64³ |
| `campfire-after.png` | `campfire_ring` (campfire), frame 40 | v0.22.0 phase 2, 256³ |
| `explosion-before.png` | `explosion_box` (explosion), frame 40 | v0.21.0, 64³ |
| `explosion-after.png` | `explosion_box` (explosion), frame 40 | v0.22.0 phase 2, 256³ |
| `smoke-before.png` | `dusk_plume` (smoke lit from behind), frame 70 | v0.21.0, 64³ |
| `smoke-after.png` | `dusk_plume` (smoke lit from behind), frame 70 | v0.22.0 phase 2, 256³ |

The after frames use the two-octave curl turbulence, the shaped emitter and
the 256³ render tier. The campfire uses lower exposure and emission, so the
ring keeps an orange body and a readable hole. The smoke frame uses the dusk
key light from behind the plume.

Rendered with `--resolution 1920x1080 --samples 2` on software Vulkan through
lavapipe (llvmpipe) on `0zquxpm8yr`, an Intel Xeon E-2386G with 4 vCPU. The
256³ plume frame took 221.5 s in an earlier run and 348 s while another build
shared the machine; the timing table in `docs/PERFORMANCE.md` records the
221.5 s run.
