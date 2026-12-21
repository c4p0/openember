# Sample scenes

Complete `.ember` projects to open as a starting point. Each one is a real
project file: the node graph, a saved 3/4 camera, a frame range and — where
it helps — keyed timeline rows. They are built from the shipped presets by
`crates/openember-graph/src/presets/samples.rs` and written by:

```sh
cargo test -p openember-graph --test samples -- --ignored
```

## The scenes

| File | Title | First look | What it shows |
| --- | --- | --- | --- |
| `campfire-night.ember` | Campfire Night | frame 90 | A ring of eight flame tongues around a cool middle, looping, raised 35° / 26° camera. Shows emitter shapes, falloff, noise and vorticity. |
| `dusk-smoke.ember` | Dusk Smoke | frame 70 | Backlit smoke with a blue rim over a dark stage, key light behind the plume. Shows a directional key, a cool rim and emission at 0.25. |
| `explosion-breakdown.ember` | Explosion Breakdown | frame 40 | A short blast on a keyed timeline: `sim.buoyancy` (0.6 → 1.4 → 0.8), `sim.turbulence` (0.3 → 0.9 → 1.2) and `render.emission` (0.45 → 0.65 → 0.35). Shows keys driving the solver and the look. |
| `candle-study.ember` | Candle Study | frame 80 | A small steady flame with keyed exposure (2.6 → 3.0 → 2.7) and turbulence wobble, looping. Shows a gentle fire and tonal tuning. |
| `jet-afterburner.ember` | Jet Afterburner | frame 60 | A hot exhaust that shoots sideways and down. Shows a directional emitter with low buoyancy and high velocity. |
| `rolling-smoke.ember` | Rolling Smoke | frame 85 | A slow, heavy billow that folds over itself on a dark stage, warm key behind and cool rim at 44%. Preview: `assets/previews/rolling_smoke.png`. |
| `fireball.ember` | Fireball | frame 30 | A short explosive fireball with an orange core and cool-rimmed smoke edge. Preview: `assets/previews/fireball.png`. |
| `candle-flame.ember` | Candle Flame | frame 55 | A small steady candle flame with a thin blue smoke tip, framed close and low. Preview: `assets/previews/candle_flame.png`. |

## Open a scene

- **In the app:** open the Library window and click **Open** on a card in the
  **Sample scenes** row. The scene loads as a project with its camera and
  timeline. Save As before editing to keep the original untouched.
- **Headless:**

```sh
openember render --project assets/samples/explosion-breakdown.ember \
  --frame 40 --resolution 1280x720 --out frames --format png
```

The samples are covered by `cargo test -p openember-graph --test samples`:
every file loads as a project, has a Simulation and a Render node, a non-flat
camera, a real frame range and compiles through the app's compile path.

## Rendered previews

The three cinematic sample scenes have rendered preview frames under
`assets/previews/`, made with the same saved camera and look as the project at
1280x720 with two samples on Mesa lavapipe Vulkan:

- `assets/previews/rolling_smoke.png` from `rolling-smoke.ember`, frame 85
- `assets/previews/fireball.png` from `fireball.ember`, frame 30
- `assets/previews/candle_flame.png` from `candle-flame.ember`, frame 55

The look ranges, camera notes and reproduce commands are in
`docs/LOOK-SPEC.md`.
