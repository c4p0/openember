# Changelog

All notable changes to OpenEmber go here. The project uses semantic versioning.

## [0.1.0] — 2026-12-11

OpenEmber is a desktop app for smoke, fire and explosions in a box. Change a
value in the panel and the viewport moves now.

What it does:

- Runs a GPU Eulerian solver and a CPU reference solver with matching results.
- Draws smoke, fire, a wax candle and a stone chimney in a raymarched box.
- Shows a live panel with every simulation and render value, plus Reset buttons.
- Plays four presets: Plume, Explosion, Candle and Chimney.
- Saves and opens scene JSON, exports OpenVDB and PNG flipbooks.
- Ships a CLI and an MCP server for headless and agent use.

The 0.1.0 window was seen under Xvfb with lavapipe: the panel, sliders, preset
list and live smoke viewport all render.

### Build history

- Phase 0: Cargo workspace, frozen core types, window with an egui panel and a
  wgpu viewport, GPU adapter setup, and CI on Linux, Windows and macOS.
- Phase 1: CPU solver with semi-Lagrangian advection, MacCormack option,
  buoyancy, gravity, vorticity, turbulence, Jacobi projection, combustion,
  boundaries and validation; it is the reference for parity.
- Phase 2: GPU solver in WGSL with the same pass order, ping-pong buffers,
  device retention, host readback and a custom test harness; parity within
  1e-3 on lavapipe.
- Phase 3: volume renderer with raymarching, blue-noise jitter, volume and
  ground shadows, blackbody fire, ACES tone mapping and offscreen stills.
- Phase 4: real parameter panel, transport keys, orbit and zoom, resolution
  presets, plume and explosion presets, and a live solver in the viewport.
- Phase 5: OpenVDB writer for `density` and `temperature`, PNG flipbooks with
  alpha, version 1 scene JSON, and four shipped presets.
- Phase 6: headless `openember-cli` with one command table, JSON output, exit
  codes, CPU fallback, `benchmark --matrix`, and an end-to-end test.
- Phase 7: `openember-mcp` stdio server at MCP revision 2025-06-18 with tools,
  resources, prompts and a working-folder path boundary.
- Solver tuning after Phase 6: recursive multigrid, threaded red-black CPU
  smoothing, device-only steps, one-pass GPU Jacobi, and device CFL substeps.
- Phase 7e: analytic wax, wick and stone-block solids in the raymarch, shared
  depth with the smoke, soft floor shadows, a warm flame light, and a chimney
  column measured against the plume.
- Phase 7d: all four presets run the burner every frame, explosion has an
  eight-frame burst then a shrinking burner, plume has a three-hole ring,
  candle and chimney have tuned sources, wind is applied in both solvers, and
  a test keeps the menu presets equal to `presets/*.json`.
- Phase 7c: multi-hole burner with per-hole noise phase, a second vorticity
  confinement pass, high-frequency ragged fuel and buoyancy, Fire group
  controls, and a 128-cubed region-count proof.
- Phase 7b: bloom at half and quarter resolution, fitted ACES with exposure
  stops and a white point, a longer second shadow march, a density-aware flame
  ramp, and a warm room gradient with ordered dither.
- Phase 7a: a stranger-facing README, MIT `LICENSE`, docs index, architecture
  page, this changelog, CI with the headless end-to-end test, and a tagged
  release workflow for Linux, macOS and Windows.

### Known gaps

- No hardware GPU was measured; all performance numbers are from lavapipe and
  the 8 ms frame gate is open.
- Exported VDB files were read by an independent OpenVDB reader but not opened
  in Blender or Houdini.
- The MCP server is stdio only, with no HTTP transport or auth.
- No VDB import, meshes, animation grids or multiple lights.
- The macOS release is arm64 only; Windows and macOS release binaries are built
  by CI but were not run here.
