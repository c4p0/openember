# Look showcase renders

Phase 1 proof frames for the v0.22.0 blackbody fire look. All four are
1920×1080 PNG stills with no UI, rendered headlessly by `openember-cli render`
from `.ember` version 4 projects. `before` uses the clean v0.21.0 git tree and
its `fire` look. `after` uses the phase 1 working tree with the blackbody
default and hot-core bloom.

| File | Scene and frame | Look |
| --- | --- | --- |
| `plume-before.png` | `look_fire` (fire plume), frame 30 | v0.21.0 artist fire ramp, bloom 0.06 / 1.0 |
| `plume-after.png` | `look_fire` (fire plume), frame 30 | v0.22.0 blackbody ramp, bloom 0.25 / 1.2 |
| `campfire-before.png` | `campfire_ring` (campfire), frame 35 | v0.21.0 artist fire ramp, bloom 0.06 / 1.0 |
| `campfire-after.png` | `campfire_ring` (campfire), frame 35 | v0.22.0 blackbody ramp, bloom 0.25 / 1.2 |

Both scenes are the shipped graph presets at 64³ grid resolution, rendered with
`--resolution 1920x1080 --samples 2` on software Vulkan through lavapipe
(llvmpipe). `plume-after.png` and `campfire-after.png` read as hotter with a
white-yellow core and visible orange skirt; the new campfire frame clips a
larger white core and loses some of the warm orange detail of the old frame.
