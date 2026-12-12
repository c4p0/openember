# OpenEmber

**A free, open-source real-time smoke and fire simulator.** Shape a flame, watch it burn, export it.

OpenEmber is a desktop app for making fire and smoke effects. You build a graph of small nodes: emitters, forces, masks, colliders and passes. The viewport updates as you type, so you can iterate in seconds instead of minutes. When it looks right, you export a PNG flipbook, a GIF, a video, an EXR image or a VDB volume for Blender, Houdini or Unreal.

Built in Rust with wgpu. Runs on Windows, macOS and Linux. MIT licence.

> **Status:** early. Version 0.x. The core works: the node graph, a GPU simulation, nine render passes, presets and exports. Expect things to move. See [Roadmap](#roadmap).

---

## Why

EmberGen is the standard for real-time fire, but it is paid and closed. OpenEmber aims to cover the parts most people use every day, in the open, with a graph you can read and change. It is not a clone. It is a smaller tool with the same habits.

## Features

**Graph**
- Node graph with typed ports: emitters, force fields, masks, colliders, simulation and render passes.
- Click a node, edit it in the inspector. Every numeric field takes keys.
- 39 presets, from a candle flame to a half-room explosion. Copy one, change it, save your own.

**Simulation**
- GPU fire and smoke solver on a 3D grid.
- Velocity, density and temperature fields with buoyancy and cooling.
- Force nodes: wind, turbulence, drag, vortex and gravity.
- Colliders: sphere and box, so smoke wraps around objects.
- Masks: sphere and box with soft edges. Keep or cut density, heat or velocity.

**Rendering**
- Nine passes: colour, density, heat, velocity, normals, depth, light and more.
- Isosurface shading for the flame core, soft billboards for the smoke.
- Live viewport with orbit, pan and zoom.

**Export**
- PNG sequence
- GIF
- MP4
- PNG flipbook (sprite sheet)
- EXR, single image and one file per pass
- VDB volume for other 3D tools

## Requirements

- Rust 1.80 or newer
- A GPU with Vulkan, DX12 or Metal support
- On Linux, the usual windowing packages: `libx11`, `libxkbcommon`, `libwayland`

## Build and run

```bash
git clone https://github.com/opencodepers/openember.git
cd openember
cargo build --release
cargo run --release -p openember
```

## Project layout

```
crates/
  openember-core      simulation grid, fields, stepping
  openember-graph     node types, ports, evaluation
  openember-render    wgpu pipelines and render passes
  openember-io        exporters: GIF, MP4, EXR, VDB, flipbook
  openember-ui        egui app, panels, inspector, theme
  openember           binary
assets/
  presets/            the preset library
  screenshots/        shots used in the docs
```

Crate names start with `openember-` and the binary is `openember`.

## Tests

```bash
cargo test --workspace
```

## Design

The interface follows the Meridian design system: one neutral palette, colour only for status, Inter and JetBrains Mono, motion that clarifies and never decorates. The tokens live in `crates/openember-ui/src/basis.rs`.

## Roadmap

- [ ] Keyframe curve editor with easing
- [ ] Multi-emitter blending weights
- [ ] Turbulence presets and a noise library
- [ ] Faster solver at 256³ and above
- [ ] Blender bridge
- [ ] Sample scenes

## Licence

MIT. See [LICENSE](LICENSE).

Presets and screenshots made with OpenEmber are yours to use.

## Credits

Made by [Cudic](https://github.com/opencodepers). Built with Rust, wgpu and egui.
