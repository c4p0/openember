# Screenshots from a real window

`assets/screenshots/ui_primer_export_dark_1600x1200.png` and
`assets/screenshots/ui_primer_export_light_1600x1200.png` (v0.27.0) are
headless UI captures taken with `--ui-shot`: one egui frame drawn with wgpu
into an offscreen texture through the same `State::draw_ui` path as the
window, at 1600x1200 on Mesa lavapipe software Vulkan (no window or display
server). `assets/screenshots/ui_primer_interactive_dark_1600x1200.png` and
`assets/screenshots/ui_primer_interactive_light_1600x1200.png` (v0.26.0) are
captures of the real OpenEmber window, not an offscreen texture. All were
taken on a Linux cloud VM with no hardware GPU.

## What the pictures show

- The Primer dark theme (default) and the Primer light theme
  (`OPENEMBER_LIGHT=1`), both styled from `@primer/primitives` tokens in
  `crates/openember-ui/src/primer.rs` with the real Octicons in
  `crates/openember-ui/src/icons_data.rs`.
- **v0.27.0 Export captures:** the showcase `vortex_plume` scene, the Export
  panel open on the MP4 format (`OPENEMBER_EXPORT=mp4`), showing the ffmpeg
  status row and the clear missing-`ffmpeg` line on this VM with Start off.
- **v0.26.0 Preferences captures:** the Campfire Night sample, whose eight
  Emitter nodes feed one Simulation.
- The Preferences panel open on the **Interactive performance** section, with
  **While orbiting or scrubbing** set to **Quarter** (the v0.26.0 capture
  hook `OPENEMBER_PREFERENCES=1`, `OPENEMBER_INTERACTIVE_SCALE=quarter`).
- The older v0.25.0 captures `ui_primer_dark_1600x1200.png` and
  `ui_primer_light_1600x1200.png` show Emitter 1 on the Emission tab with the
  Blend weight row and remain in `assets/screenshots/`.

## How they were captured

v0.27.0 Export captures (headless, no display server):

```sh
LD_LIBRARY_PATH=/path/to/lavapipe/libs \
VK_ICD_FILENAMES=/path/to/lvp_icd.json \
WGPU_BACKEND=vulkan \
OPENEMBER_EXPORT=mp4 \
./target/release/openember --ui-shot assets/screenshots/ui_primer_export_dark_1600x1200.png --size 1600x1200 --view export
```

Add `OPENEMBER_LIGHT=1` for the light theme. `OPENEMBER_EXPORT=mp4` also opens
the Export panel on MP4 with the missing-`ffmpeg` message and Start off when
`ffmpeg` is not on the `PATH`.

The v0.26.0 real-window run used the release build of the app (`cargo build --release -p
openember-app`) with the software Vulkan ICD file pointed at
`libvulkan_lvp.so` and `WGPU_BACKEND=vulkan`. A virtual X server holds the
1600x1200 screen:

```sh
Xvfb :99 -screen 0 1600x1200x24 -nolisten tcp &
export DISPLAY=:99
export VK_ICD_FILENAMES=/path/to/lvp.json   # ICD with library_path to libvulkan_lvp.so
export WGPU_BACKEND=vulkan
```

Dark theme (v0.27.0 Export capture):

```sh
OPENEMBER_WINDOW=1600x1200 \
OPENEMBER_PROJECT=assets/samples/campfire-night.ember \
OPENEMBER_EXPORT=mp4 \
OPENEMBER_PAUSED=1 \
./target/release/openember
```

Light theme: the same command with `OPENEMBER_LIGHT=1`.

Dark theme (v0.26.0 Preferences capture):

```sh
OPENEMBER_WINDOW=1600x1200 \
OPENEMBER_PROJECT=assets/samples/campfire-night.ember \
OPENEMBER_PREFERENCES=1 \
OPENEMBER_INTERACTIVE_SCALE=quarter \
OPENEMBER_PAUSED=1 \
./target/release/openember
```

Light theme: the same command with `OPENEMBER_LIGHT=1`.

After the window has drawn its frame (about 30 to 40 s on lavapipe at
1600x1200), the root window is read with `xwd -root -silent -out dark.xwd`
and the XWD image is converted to PNG. The `OPENEMBER_WINDOW`,
`OPENEMBER_PROJECT`, `OPENEMBER_PREFERENCES`, `OPENEMBER_INTERACTIVE_SCALE`,
`OPENEMBER_PAUSED`, `OPENEMBER_NODE_TAB`, `OPENEMBER_SELECT` and
`OPENEMBER_EXPORT` variables are capture hooks in `crates/openember-app/src/startup.rs`; the app itself needs
no test-only rendering path. `--ui-shot out.png --size 1600x1200 --view
interactive` draws the same Preferences section headlessly.
