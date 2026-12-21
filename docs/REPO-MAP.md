# Repository map

Where everything lives. Start at the top, go down when you need one file.

## Top level

| Path | What it holds |
| --- | --- |
| `Cargo.toml` | The workspace and its version, one number for every crate. |
| `README.md` | What OpenEmber is, how to run it, the feature list and the screenshots. |
| `CHANGELOG.md` | One section per release, newest first. |
| `LICENSE` | MIT licence. |
| `docs/` | The guide, the roadmap, the formats, the performance tables and this map. |
| `assets/` | The screenshots, the showcase renders, the five sample scenes in `assets/samples/` and the sample meshes and volumes the presets read. |
| `testdata/` | Tiny files for the tests: an OBJ, a VDB-lite volume and two broken files. |
| `.github/workflows/` | `ci.yml` (the checks on three systems), `showcase.yml` (software-Vulkan showcase renders on the samples) and `release.yml` (the three builds, the source archive and `SHA256SUMS`). |

## Crates

| Crate | What it owns |
| --- | --- |
| `openember-core` | The grid, the volume arrays, the simulation parameters and the multi-grid plan (`multigrid.rs`). No device. |
| `openember-gpu` | The wgpu solver, the compute passes and `headless()` for a device without a window. |
| `openember-render` | The raymarch, the nine passes (`pass.rs`), the look settings and the readback. |
| `openember-graph` | Nodes, links, the document (`document.rs`), the project file (`project.rs`, with the undo history), the node parameters (`params/`, with the grid list in `params/grids.rs`), presets including the sample scenes (`presets/samples.rs`), the turbulence library (`turbulence.rs`), compile, particles and variations. |
| `openember-io` | Scene JSON, real OpenVDB read (`vdb_read.rs`, OpenVDB-rs) and write (`vdb.rs`), and the export loop (`export/`). |
| `openember-mesh` | Reads an OBJ file into triangles. |
| `openember-ui` | The GitHub Primer tokens (`primer.rs`), Octicon paths and rasteriser (`icons.rs`, `icons_data.rs`), and the theme pieces that more than one crate draws. |
| `openember-library` | The preset library and its folders, preset saving (`save.rs`), the recent list (`recent.rs`), thumbnails and the settings file (`settings.rs`). |
| `openember-look` | Reference stills for the look. |
| `openember-cli` | The `openember-cli` binary, one JSON object a command. |
| `openember-mcp` | MCP tools over stdio around the CLI. |
| `openember-app` | The window: every panel, every window and the headless picture hook. |

## The app crate, by area

| File | What it draws or does |
| --- | --- |
| `app.rs` | `State`, the tabs, the view modes, the menu actions and `ShotView`. |
| `project_file.rs` | Saves and opens the `.ember` project, and the export window inside it. |
| `project_manager.rs` | The Project manager window: the grid, the search box, New and Delete. |
| `multigrid.rs` | The extra grids of the Simulation node and the solvers that step them. |
| `grid_panel.rs` | The grid list of the Simulation node: resolution, memory and box toggle. |
| `key_list.rs` | The key list beside the curves: rows, seek, delete and the frame ruler. |
| `start_state.rs` | The start card: Project manager, New project and the recent projects. |
| `save_preset.rs` | The save-as-preset dialog, with the folder field. |
| `startup.rs` | Builds the state, opens a preset and sets up a headless picture. |
| `window.rs` | The event loop and the winit window. |
| `panels.rs` | The splits, the menu bar, the viewport area, the floating windows. |
| `paint.rs` | Draws one frame with egui and wgpu. |
| `layout.rs` | The panel rects, the dividers and the saved splits. |
| `menu.rs` | The File, Edit and License menus. |
| `viewport_bar.rs` | The pass buttons, the corner label and the Library button. |
| `render_tab.rs` | The Render tab: one dropdown per pass (Combined, Motion Vector, Six Point, Data). |
| `pass_kind.rs` | The four outputs, their pass, tag, channels and layer names. |
| `scene_view.rs` | The Scene view menu and its rows. |
| `timeline_bar.rs` | The timeline, its rows, keys and curve editor button. |
| `graph_panel.rs`, `graph_canvas/`, `graph_tree.rs` | The node graph canvas, its tools and its tree. |
| `node_details.rs`, `palette.rs` | The node info rows, the reset and randomize menu, the palettes. |
| `*_panel.rs` | One module per node family: emitter, force, collider, mask, particle, import, oscillator, modulator, mesh, colour, scene, shape. |
| `import_files.rs` | Reads the OBJ and VDB of an Import node, with the plain error lines. |
| `export_panel.rs` | The Export window: settings, dry run, progress and the folder it wrote. |
| `variations_panel.rs` | The Export variations window: rows, count, Run all and progress. |
| `export_source.rs` | Renders a document frame by frame on its own device. |
| `library_view.rs`, `library_card.rs`, `library_state.rs` | The Library window: presets, the Sample scenes row and the cards. |
| `force_panel.rs`, `node_extra_panel.rs` | The Turbulence library dropdown on the Turbulence Force and Simulation → Shredding tabs. |
| `export_fields.rs`, `export_estimate.rs` | The settings grid and the size and time estimate. |
| `sprite_map.rs` | The particle puffs as sprites or points. |
| `shortcuts.rs` | The one key map, the Shortcuts window and the command list. |
| `stepping.rs`, `preferences.rs` | Incremental seek scheduling (`SeekJob`, 12 ms budget), play/pause/step state, and the Preferences interactive render-scale setting. |
| `ui_shot.rs`, `stats_run.rs` | The headless picture (`--ui-shot`, `--view interactive`) and the headless timing table. |

## Tests

| Where | What it proves |
| --- | --- |
| `crates/*/tests/*.rs` | Behaviour per crate: solver steps, passes, presets, particles, import, curves. |
| `crates/openember-app/src/*_tests.rs` and `mod tests` blocks | The panels, the export source and the picture hook. |
| `docs/VDB.md`, `examples/plume.vdb`, `examples/README.md` | Covered OpenVDB grids and limits, the round-trip sample, and the `vdb` CLI/MCP command. |
| `testdata/` | The files those tests read. |

A test that needs a GPU adapter returns early unless `OPENEMBER_GPU_TESTS=1` is
set. The CI job on Ubuntu sets it, because lavapipe gives that runner a software
Vulkan device. Windows and macOS skip those tests and run everything else.
