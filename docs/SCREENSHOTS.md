# Screenshots from a real window

`assets/screenshots/ui_primer_dark_1600x1200.png` and
`assets/screenshots/ui_primer_light_1600x1200.png` are captures of the real
OpenEmber window, not an offscreen texture. They were taken on a Linux cloud
VM with no hardware GPU, under Xvfb and the Mesa lavapipe software Vulkan
driver.

## What the pictures show

- The Primer dark theme (default) and the Primer light theme
  (`OPENEMBER_LIGHT=1`), both styled from `@primer/primitives` tokens in
  `crates/openember-ui/src/primer.rs` with the real Octicons in
  `crates/openember-ui/src/icons_data.rs`.
- The Campfire Night sample (`assets/samples/campfire-night.ember`), whose
  eight Emitter nodes feed one Simulation.
- Emitter 1 selected with the **Emission** tab open, so the new **Blend
  weight** row (0 to 1, here 1.000) is visible beside Fuel and Temperature.

## How they were captured

The run used the release build of the app (`cargo build --release -p
openember-app`) with the software Vulkan ICD file pointed at
`libvulkan_lvp.so` and `WGPU_BACKEND=vulkan`. A virtual X server holds the
1600x1200 screen:

```sh
Xvfb :99 -screen 0 1600x1200x24 -nolisten tcp &
export DISPLAY=:99
export VK_ICD_FILENAMES=/path/to/lvp.json   # ICD with library_path to libvulkan_lvp.so
export WGPU_BACKEND=vulkan
```

Dark theme:

```sh
OPENEMBER_WINDOW=1600x1200 \
OPENEMBER_PROJECT=assets/samples/campfire-night.ember \
OPENEMBER_SELECT="Emitter 1" \
OPENEMBER_NODE_TAB=2 \
./target/release/openember
```

Light theme: the same command with `OPENEMBER_LIGHT=1`.

After the window has drawn its frame (about 30 to 40 s on lavapipe at
1600x1200), the root window is read with `xwd -root -silent -out dark.xwd`
and the XWD image is converted to PNG. The `OPENEMBER_WINDOW`,
`OPENEMBER_NODE_TAB`, `OPENEMBER_PROJECT` and `OPENEMBER_SELECT` variables
are capture hooks in `crates/openember-app/src/startup.rs`; the app itself
needs no test-only rendering path.
