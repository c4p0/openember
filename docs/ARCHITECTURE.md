# Architecture

OpenEmber is a Cargo workspace with twelve crates. `openember-core` holds the
frozen types (`Grid`, `SimParams`, `Volume`, `Solver`, `Exporter`), the CPU
solver, the command table and the parameter table. `openember-graph` holds the
node graph document (nodes, typed links, one JSON file) and compiles it to the
frozen `SimParams` plus an emitter list. `openember-gpu` holds the
wgpu device picker and `GpuSolver`, whose WGSL passes live in `solver/*.wgsl`.
`openember-render` is the volume raymarcher. `openember-io` writes OpenVDB, PNG
flipbooks and scene JSON. `openember-ui` draws the egui panel and owns
`UiState`. `openember-app` joins the window, solver and renderer.
`openember-cli` runs the same work with no window, and `openember-mcp` exposes
that CLI as MCP tools over stdio. `openember-look` is the CPU reference look,
`openember-library` holds presets and settings, and `openember-mesh` holds mesh
loading helpers.

The solver takes a scene's `SimParams` and a `Grid` and steps density,
temperature and velocity. The CPU path in `openember-core` is the reference;
the GPU path in `openember-gpu` runs the same order in compute passes and keeps
its fields on the device. `step_device` writes the current density and
temperature into two `R32Float` 3D textures, so the renderer never needs a host
copy. The CFL count comes from a device speed reduction and a 4-byte readback.

The renderer binds those textures, raymarches them with a blue-noise jitter,
accumulates while paused, and tone maps to the window. The render tiers are
128³ for the live viewport, 256³ as the default still and headless tier
(`RenderParams::render_resolution`), and 512³/768³ when memory allows. Headless
stills accumulate 8 samples by default (`--samples` 1 to 1024) in linear HDR
with a 5-tap edge-aware filter; the look block is 372 floats with the studio
stage, soot material, rim, shear and 4D detail. The CLI can call the same
`VolumeRenderer` path for a still (`render_screenshot_gpu`). Export reads the
volume once: `openember-io` writes the VDB grids, the front-view PNG flipbook, or
the version 1 scene JSON. The app, CLI and MCP server all end in the same
`openember_core` types, so a scene made by one front end opens in another.

```text
             scene JSON (openember-io)
                       |
        +--------------+---------------+
        |              |               |
  openember-app   openember-cli   openember-mcp
        |              |               |
        +--------------+---------------+
                       |
                 openember-core
             SimParams, Grid, Volume
                  /           \
        CPU solver            openember-gpu
     (reference, threaded)   WGSL step, CFL
                  \           /
               density + temperature
                       |
               openember-render
             raymarch, shadows, HDR
                 /           \
          window surface   PNG still
                       |
                 openember-io
          VDB, flipbook, scene JSON
```
