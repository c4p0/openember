# OpenEmber

**A free, open-source real-time smoke and fire simulator.** Shape a flame, watch
it burn, export it.

OpenEmber is a desktop app for making fire and smoke effects. You build a graph
of small nodes: emitters, forces, masks, colliders and passes. The viewport
updates as you type, so you can iterate in seconds instead of minutes. When it
looks right, you export a PNG sequence, a flipbook, a GIF, an MP4, an EXR image
or a VDB volume for Blender, Houdini or Unreal.

Built in Rust with wgpu. Runs on Windows, macOS and Linux. MIT licence.

> **Status:** early. Version 0.x. The core works: the node graph, a GPU
> simulation, nine render passes, 40 presets and the exports. Expect things to
> move. See [Roadmap](#roadmap).

---

## Why

EmberGen is the standard for real-time fire, but it is paid and closed.
OpenEmber aims to cover the parts most people use every day, in the open, with a
graph you can read and change. It is not a clone. It is a smaller tool with the
same habits.

## Features

**Graph**
- Node graph with typed ports: emitters, force fields, masks, colliders,
  simulation and render passes.
- Click a node, edit it in the inspector. Every numeric field takes keys.
- 40 presets, from a candle flame to a box mask that slices a plume in half.
  Copy one, change it, save your own.

**Simulation**
- GPU fire and smoke solver on a 3D grid.
- Velocity, density and temperature fields with buoyancy and cooling.
- Force nodes: wind, turbulence, drag, vortex and gravity.
- Colliders: sphere and box, so smoke wraps around objects.
- Masks: sphere and box with soft edges. Cut density, heat, both or velocity;
  key the cut on the timeline.
- Mesh shapes: a source can take the form of a Wavefront OBJ model.
- Moving shapes: a source can be keyed to move, scale and change strength.

**Rendering**
- Nine passes: colour, shaded, density, temperature, velocity, pressure,
  matte, depth and isosurface.
- Isosurface shading for the flame core, soft billboards for the smoke.
- Live viewport with orbit, pan and zoom.

**Export**
- PNG sequence
- GIF
- MP4
- PNG flipbook (sprite sheet)
- EXR, linear HDR, either the beauty pass alone or one file with every pass as
  its own layer
- VDB volume for other 3D tools

## Requirements

- Rust 1.95 or newer
- A GPU with Vulkan, DX12 or Metal support
- On Linux, the usual windowing packages: `libx11`, `libxkbcommon`, `libwayland`

## Build and run

```bash
git clone https://github.com/opencodepers/openember.git
cd openember
cargo build --release
cargo run --release -p openember-app
```

The `openember` binary lives in `crates/openember-app`, so the shorter form is
`cargo run --release -p openember-app`, or install it with:

```bash
cargo install --path crates/openember-app
openember
```

On a machine with no window and no GPU, the CLI still runs the CPU fallback:

```bash
cargo run --release -p openember-cli -- doctor --json
```

## Project layout

```
crates/
  openember-app        the window, panels, inspector, gizmos; binary `openember`
  openember-cli        headless commands, one JSON object each
  openember-mcp        the same commands as MCP tools over stdio
  openember-core       simulation grid, fields, CPU stepping
  openember-gpu        wgpu solver shaders and dispatches
  openember-graph      node types, ports, presets, keyframes, compilation
  openember-render     wgpu pipelines and the nine render passes
  openember-look       the graded look: tonemap, bloom, depth of field
  openember-io         exporters: GIF, MP4, EXR, VDB, flipbook
  openember-library    the preset library, cards and thumbnails
  openember-mesh       the OBJ reader and mesh sampling
  openember-ui         egui theme tokens and the shared widgets
assets/
  library/             preset cards
  screenshots/         shots used in the docs
docs/                  guide, architecture, formats, performance, progress
```

Crate names start with `openember-` and the app binary is `openember`.

## Tests

```bash
cargo test --workspace
```

GPU tests run on a real Vulkan adapter when one is present. Without one they
print `openember: GPU tests skipped, no Vulkan adapter found` and the CPU tests
still run.

## Design

The interface follows the Meridian 1.1 design system: one ink palette, colour
only for meaning, radius 4 / 8 / 12 / 20, hairlines before shadows. The tokens
live in `crates/openember-ui/src/meridian.rs`.

## Roadmap

- [ ] Multi-emitter blending weights
- [ ] Turbulence presets and a noise library
- [ ] Faster solver at 256³ and above
- [ ] Blender bridge
- [ ] Sample scenes

## Documentation

- [docs/guide.md](docs/guide.md): the full guide, every feature and flag.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): crate map and data flow.
- [docs/FORMATS.md](docs/FORMATS.md): VDB, EXR, flipbook and scene JSON.
- [docs/PERFORMANCE.md](docs/PERFORMANCE.md): benchmark method and tables.
- [docs/AI.md](docs/AI.md): CLI command table and MCP setup.

## License

MIT. See [LICENSE](LICENSE).

Presets and screenshots made with OpenEmber are yours to use.

## Credits

Made by [Cudic](https://github.com/opencodepers). Built with Rust, wgpu and egui.
