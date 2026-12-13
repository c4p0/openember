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
> simulation, nine render passes, 55 presets and the exports. Expect things to
> move. See [Roadmap](#roadmap).

---

## Why

EmberGen is the standard for real-time fire, but it is paid and closed.
OpenEmber aims to cover the parts most people use every day, in the open, with a
graph you can read and change. It is not a clone. It is a smaller tool with the
same habits.

## Features

**Graph**
- Node graph with typed ports. One Simulation node feeds one Render node, and
  the viewport updates as you type.
- Click a node, edit it in the inspector. Keyable numbers take a key from the
  diamond or from a right-click on the number.
- 55 graph presets and a library of 53 cards, from a candle flame to a plume
  cut by a box mask. Copy one, change it, save your own.

**Node families**
- **Emitters:** emitter, particle emitter, shapes (box, sphere, cylinder, cone,
  torus, plane, capsule), shape transform, blend, modifier and noise.
- **Forces:** wind, turbulence, drag, vortex, gravity, line, ring, point push,
  vector field and vorticles, with falloff and a channel mask.
- **Colliders:** box, sphere, plane, cylinder and an OBJ mesh, with bounce,
  friction, one-way faces and kill on contact.
- **Masks:** sphere and box regions that cut density, heat, both or velocity.
- **Modulators:** a value that moves over the timeline.
- **Colour:** ramp, gradient map and hue, saturation and brightness.
- **Scene:** point light, directional light, ambient, camera, tone curve,
  skybox, ground, volume shade.
- **Volume processing:** blur, remap and transform, chained between the
  solver and the render on a Volume pin.
- **Import:** an OBJ mesh as a solid or as an emitter surface, a volume grid
  from a file, a camera shot from JSON, and a MIDI file.
- **Timeline:** keys on fuel, rate, temperature, buoyancy, wind, blur radius,
  light intensity and the render values, with linear, smooth and step reaches
  and a curve editor.

**Simulation**
- GPU fire and smoke solver on a 3D grid at 128 cubed by default.
- Velocity, density and temperature fields with buoyancy, cooling, vorticity
  and pressure.
- Mesh sources load a Wavefront OBJ file and its wireframe draws in the
  viewport.

**MIDI**
- A `.mid` file is read in full: tempo, track names and every note.
- Each channel drives one value with a gain and an offset, so a drum hit can
  pulse the fuel. Notes draw as blocks over the timeline.

**Rendering**
- Passes: beauty, density, temperature, velocity, pressure, matte, depth,
  isosurface and shaded.
- A ground shadow pass that reads the volume after the processing nodes.
- Live viewport with orbit, pan and zoom.

**Export**
- PNG sequence
- GIF
- MP4
- PNG flipbook (sprite sheet)
- EXR, linear HDR, the beauty pass alone or one file with every pass as a layer
- VDB volume for other 3D tools

## Roadmap

- [ ] Multi-emitter blending weights
- [ ] Turbulence presets and a noise library
- [ ] Faster solver at 256³ and above
- [ ] Blender bridge
- [ ] Sample scenes

## Documentation

- [docs/ROADMAP.md](docs/ROADMAP.md): the plan to EmberGen parity, one checkbox an item.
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
