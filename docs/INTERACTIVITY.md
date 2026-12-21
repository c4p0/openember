# Interactive playback, scrubbing and resolution

OpenEmber 0.26.0 keeps the interface responsive while the solver works. The
playback controls, the scrub bar and the camera all run while simulation
substeps continue.

## Pause, play and step

- **Space** (or the **Play** / **Pause** button in the transport and the
  timeline bar) starts and stops playback.
- **Step** in the transport, the step buttons in the timeline bar, or the
  **Z** shortcut advance exactly one frame while paused. A step cancels a scrub
  that is still in flight and advances from the frame on screen.
- Play and Step are always safe during a camera drag: the frame advances after
  the camera input is applied.

## Scrubbing without freezing the window

A timeline scrub (`click` or drag on the track, the key list **Seek**, or
**Reset**) no longer blocks the window until the target frame is reached. It
posts a seek job and solves toward the target across frames:

- Each frame runs solver steps for up to 12 ms (at least one step), then
  returns to the event loop for input and painting. A slow 256³ step takes one
  step a frame; a fast 32³ scene catches up in one frame.
- The window keeps repainting, the camera still moves, and a new click on the
  timeline retargets the seek in flight. A backwards seek resets the scene and
  then steps forward, as before.
- Input is not applied mid-step for intermediate frames; the keys of the final
  frame are applied when it arrives, and the result is the same frame and
  simulation state the old blocking path produced.
- The window only sleeps when nothing is playing, scrubbing or accumulating.

The scheduling rule lives in `crates/openember-app/src/stepping.rs`
(`SEEK_FRAME_BUDGET`, `steps_fit_in_frame`, `SeekJob`, `advance_seek`) and has
unit tests for the budget, the final frame and retargeting. Headless captures
keep the synchronous path.

## Resolution downgrade while interacting

**Preferences → Interactive performance → While orbiting or scrubbing** has
three choices:

| Choice | Viewport render scale while interacting |
| --- | --- |
| **Off** | full resolution all the time |
| **Half** (default) | half width and height (one quarter of the pixels) |
| **Quarter** | quarter width and height (one sixteenth of the pixels) |

The interaction window starts on a camera drag, pan, tilt, zoom wheel or a
timeline scrub, and ends 180 ms after the last input. The renderer
(`openember-render`) then renders its HDR raymarch and accumulation chain at
the smaller size and lets the tonemap blit upscale to the full viewport; at
full scale it takes the exact original path. When the interaction ends the
viewport returns to full resolution and the sample accumulation restarts.

**What this changes and what it does not:** this lowers the viewport image
resolution only. The simulation grid keeps its picked size and the solver
keeps stepping during the scrub or camera move. The caption under the row says
so. The setting is stored in the preferences (`interactive_scale`) in the user
settings and in each `.ember` project.

## Capture hooks

The new Preferences section can be captured from a real window with
`OPENEMBER_PREFERENCES=1` (and `OPENEMBER_INTERACTIVE_SCALE=quarter` to select
a choice). A headless capture uses `--ui-shot out.png --size 1600x1200 --view
interactive`. See `docs/SCREENSHOTS.md`.
