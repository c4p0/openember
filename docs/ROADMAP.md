# OpenEmber — roadmap to 100% of EmberGen (written 2026-12-13)

Cudic: "i want atleast 80% of embrgen and its hotkeys ui should all be the same ... maek a roadmap
to 100% of embergen so we can check it off".

Target now: 80% by parity of UI, hotkeys and features. Then 100% by feature, with honest notes on
solver tuning and speed, which are years of work.

Reference: EmberGen 0.5.3.2 docs (docs.jangafx.com/embergen) + the screenshot he sent.

## A. UI layout (must match EmberGen)
- [x] Four panels: Node Graph (top left), Viewport (top right), Node Details (below graph), Timeline (bottom full width).
- [ ] Each panel: drag the edge to resize, move icon to swap panels, fullscreen icon.
- [x] Menubar: File, Edit, License. Window controls at the right.
- [x] Status bar: VRAM used/total, GPU usage %, Sim time, Render time, UI framerate, particle count.
- [x] Viewport tabs: Scene, Render, Export, plus Camera and Preview.
- [x] Viewport view dropdown: Simulation (M), Unlit (U), Bounding Box (B), Shapes (H), Backplates (Shift+B, greyed: no backplate yet), Masking, Manipulators (Shift+Q), Move/Rotate/Scale (Shift+8/9/0), Entity icons, Camera gizmo, Render Quality (Ctrl+1/2/3).
- [x] Node Graph: search box, graph tree, randomize seeds, fit to view, focus node, reset zoom, fullscreen, minimap.
- [x] Node Details: search, key filter, reset/randomize menu per row, override state per row (none / timeline / pin).
- [ ] Node Details: parameter tabs (the rows are one list, not tabs yet).
- [ ] Timeline: snap to frames, fit keys, reset zoom, fullscreen, transport, prev/next key, loop area, seconds or frames (Shift+F), curve editor, per-node key list.
- [ ] Project Manager window with recent presets.

## B. Hotkeys (exact EmberGen bindings)
- [x] Space play/pause. R reset. Z next frame. Left/Right previous/next key. L toggle loop. Shift+F frames vs seconds.
- [ ] Viewport: Alt+LMB pan, Ctrl+LMB zoom, Shift+LMB tilt, MMB drag pan, wheel zoom. T frame active shape. Numpad 1/3/7 front/right/top, 2/4/6/8 orbit (+Ctrl pan), +/- zoom, 9 roll.
- [ ] U unlit, M simulation, B bounding box, H shapes, Shift+B backplates, Shift+Q manipulators, 8/9/10 move/rotate/scale.
- [x] Ctrl+Z undo, Ctrl+Y / Ctrl+Shift+Z redo, Delete/Backspace delete, Ctrl+Q quit.
- [x] Ctrl+Return command palette, Ctrl+P parameter palette, Ctrl+Shift+O project palette.
- [ ] Ctrl+H create note.
- [ ] Node toggle with Shift+click; multi-select with Shift+LMB.
- [x] Shortcuts window in Preferences: search, rebind, reset one, reset all.

## C. Features to reach 80%
- [x] Node graph with canvas, links, node toggle, notes, auto layout.
- [x] Emitters and shapes, forces, colliders, masks, blend, second simulation.
- [x] Timeline, keyframes, curve editor, loop, substeps.
- [x] Render passes, HDR, multi-layer EXR, VDB, flipbook, image sequence.
- [x] Preset library with thumbnails.
- [x] Node graph tree and minimap.
- [x] Parameter search and override states (name filter, keyed filter, none / timeline / pinned chip on each row).
- [x] Command, parameter and project palettes.
- [x] Override states drive the timeline: pinned holds its value, timeline follows the keys, none returns to the untracked value.
- [x] EmberGen-style dropdowns per pass (Combined, Motion Vector, Six Point, Data) (tests in `crates/openember-app/src/pass_kind.rs` and `export_source_tests.rs`, `ui_render_passes.png`).
- [x] Particles node and particle view (tests in `tests/particle_step.rs`, `sprite_map` and `ui_node_particles.png`).
- [x] Import node for OBJ/VDB (tests in `tests/import_node.rs` and `import_files.rs`, `ui_node_import.png`).
- [x] Oscillator and modulator nodes (pin override) (tests in `tests/oscillator_node.rs` and `tests/modulator_write.rs`, `ui_node_oscillator.png`).
- [x] Export variations (randomized) window (tests in `crates/openember-graph/src/variations.rs` and `document.rs`, `ui_variations.png`).
- [ ] Dynamic simulation (simulation node over several grids).
- [ ] Presets saved as .ember-compatible names and folders.
- [ ] Real GPU performance: target 30 fps at 256^3 on hardware.
- [ ] 512^3 and 768^3 grids via slab solver (in progress).

## D. Features to reach 100%
- [ ] Solver tuning parity: projection quality presets, pressure iterations, MacCormack advection, sub-grid turbulence.
- [ ] AOVs and render settings parity (shadows, self shadow, scattering, emission ramps, color mapping).
- [ ] Node set parity: every EmberGen node, with the same tabs and parameter names.
- [ ] Particle system parity: emission, forces on particles, sprite render.
- [ ] Real-time viewport at 60 fps at 256^3 on a mid GPU.
- [ ] Full keybinding editor and preferences parity.
- [ ] Headless CLI, render farm scripts, sequencer export.
- [ ] Documentation and examples for every node.

## How we check it off
Each item is a checkbox in `docs/ROADMAP.md` in the repo. One turn lands one group, and its
checkbox changes only when a test or a screenshot proves it.
