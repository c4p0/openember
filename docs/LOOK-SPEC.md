# Look spec — v0.23.0 showcase presets

The final look pass uses one studio rig and one saved camera contract for the
twelve showcase scenes. Every shipped preset also carries the same contract so
no preset opens on a flat sky, a beige floor or a bare box edge.

## Twelve showcase scenes

| Scene | Shot | Camera and look notes |
| --- | --- | --- |
| `look_fire` | Fire plume, frame 45 | Warm 3000 K key, 8000 K rim at 25% of key, dark studio ground, 3/4 low saved camera around the plume; emission 0.15, exposure 1.25, velocity 1.5 m/s, round ragged top at frame 45. |
| `campfire_ring` | Campfire ring, frame 40 | Warm key and cool rim, exposure 1.5 and emission 0.175, eight inward-leaning noisy flame sources on a 0.40 m ring with a dark middle, 26° camera at radius 2.55. |
| `explosion_box` | Explosion, frame 40 | Warm key inside a short blast, cool rim edge, dark studio backdrop and floor, hero frame. |
| `dusk_plume` | Backlit smoke, frame 70 | Warm key behind (azimuth 140°, elevation 20°) and an 8000 K rim at 45% of key (azimuth 195°, elevation 22°), exposure 2.5, multiple scattering 0.25, dark blue-grey backdrop, blue rim line on thin edges. |
| `candle` | Small steady flame | Low ambient, warm key, cool faint rim, compact camera framing the wick flame. |
| `fire_tornado` | Spinning fire column | Warm key and cool rim outline, dark ground, camera framing the full column. |
| `jet_engine` | Sideways hot exhaust | Warm key on the jet, cool rim edge, dark stage floor, low 3/4 side camera. |
| `muzzle_flash` | Fast flat flash | Warm flash core, cool rim, dark backdrop, tight low camera. |
| `steam_vent` | Thin steam column | Cool rim at 40% of warm key, dark studio backdrop and ground, full-height camera. |
| `chimney_smoke` | Wind-bent smoke | Warm key with 8000 K rim, dark ground, 3/4 camera with room for the drift. |
| `ghost_wisp` | Pale curling ribbon | Low warm key, cool rim, dark ground and backdrop, sideways 3/4 camera. |
| `thin_haze` | Low thin haze sheet | Warm key across the sheet, cool rim edge, dark floor and backdrop, low wide camera. |

## Camera contract

- `camera_on = true`, non-zero target and radius, 3/4 low yaw/pitch.
- Vertical FOV 23–28 degrees, about 40–50 mm on a 36 mm wide sensor at 16:9.
- The saved camera is used by both the CLI render farm and the viewport.

## Look ranges

- Key temperature 2500–3500 K; rim temperature 6000–9000 K.
- Rim on, ratio 0.25–0.45 of key.
- Stage on, dark rough ground on, gradient backdrop with dark top and bottom.
- Exposure 0.1–6.0, bloom strength 0–0.4, bloom threshold 1.0–1.5.
- Key temperature 2500–3500 K, rim temperature 6000–9000 K, rim ratio 0.25–0.45.

## Final tuning notes (0.23.0)

- Blackbody colour in the look path uses `300 + temperature * 760` K capped at
  1950 K; emission above a 1.2 peak rolls off through a luminance-preserving
  shoulder `1.2 + (peak - 1.2) / (1 + (peak - 1.2) * 0.25)`.
- Rim: phase `0.25 + 0.75 * dot²`, rim transmittance marched 10 steps toward
  the rim light with 0.95 absorption, cubed in the light term, blue-biased
  colour `look_rim() * (0.40, 0.66, 1.32)` at gain 29, thin-skin weight with
  dense smoke and hot gas excluded.
- Campfire is a ring of eight noisy soft-sphere sources leaning toward the
  axis (buoyancy 1.3, vorticity 3.0, turbulence 2.4), not a torus wall.
- Curl shear twist 1.65 and cross-shear 0.72, scaled by height.
- Detail noise runs at 2.4× base scale with strength 0.48 and interior carve
  0.70.
