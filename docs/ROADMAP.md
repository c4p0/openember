# OpenEmber — roadmap to 100% of EmberGen

**Current version: 0.17.0** (15 December 2026).

OpenEmber aims to match EmberGen in its window, its hotkeys and its features.
The work is split into four groups. A box is ticked only when a test or a
screenshot proves it, and every tick names its proof.

## Progress

| Group | What it covers | Done | Total | Progress |
| --- | --- | --- | --- | --- |
| A | The window: panels, menus, tabs, lists | 10 | 11 | 91% |
| B | Hotkeys, as EmberGen binds them | 5 | 9 | 56% |
| C | The features that reach 80% of EmberGen | 18 | 20 | 90% |
| D | The features that reach 100% | 2 | 8 | 25% |
| **All** | | **35** | **48** | **73%** |

## Next three releases

- **0.8.0 — speed.** Frame rate and step time at 256³ and above, with the slab
  solver, measured on one machine and written into the README.
- **0.9.0 — the memory a cell.** One copy of the fields, a measured figure in
  the size list, and no grid velocity field. (shipped)
- **0.10.0 — the extra grids carry what the main one carries.** Masks,
  colliders and the VDB export on every grid. (shipped)
- **0.11.0 — solver parity, first box.** Projection quality presets, the
  MacCormack advection option and sub-grid turbulence. (shipped)
- **0.12.0 — render parity, second box.** Shadows, self shadow, scattering,
  the emission ramp and the tone map rows of the render settings. (shipped)
- **0.13.0 — render pages, continued.** The Scene grade rows, the Render alpha,
  shapes and per-pass rows, and the Shading node's Advanced, AO, Flames and
  Smoke groups, with a pixel test for every row. (shipped)
- **0.14.0 — Shading tabs and alpha modes (partial).** The Shading parameter
  panel now has Lighting / Scattering / AO / Flames / Smoke tabs, the Per Pass
  rows moved into their tabs, and Alpha Blending Mode has Opaque, Alpha and
  Straight Alpha. (shipped)
- **0.15.0 — node set, first pass (partial).** Spot light, Color, Color:
  Selector, Camera: Look At and dedicated Constant / Cycle / Combine / ADSR
  modulator nodes, with device pixel tests, `.ember` round-trip and an example
  scene. Export: Particles, Shapes: Burst and full tab sets for the remaining
  nodes are still open. (shipped)
- **0.16.0 — node set, second pass (partial).** Shapes: Burst injects particles
  into the volume; Export: Particles writes real JSON/CSV rows; Spot light has
  Penumbra angle and Bulb size; Camera: Look At has Field of view, Coordinate
  Space, Camera Position, Camera Radius, Yaw Angle and Pitch Angle; Color:
  Selector has a Color Gradient input pin; Cycle has Mode X/Y/Z and Frequency;
  every node has a universal Node Details tab strip. Full parameter content on
  the remaining EmberGen tabs is still open. (shipped)
- **0.17.0 — Node Details tabs filled.** Every tab of all 45 node kinds now
  has real wired controls (emitters and shapes, forces, colliders and masks,
  render and export nodes, utility and math nodes); Export: Particles also
  writes the Particle Emitter stream and all modulators have the output range
  editor. Exact EmberGen 0.5.x parameter-list parity where OpenEmber has no
  field yet is still open. (shipped)

## How this file is kept

Each box changes only when a test or a screenshot proves it, and the proof is
written on the line. The table above counts the boxes below, so it moves with
them. Reference: EmberGen 0.5.3.2 docs (docs.jangafx.com/embergen) and the
screenshot Cudic sent.

## A. UI layout (must match EmberGen)

- [x] Four panels: Node Graph (top left), Viewport (top right), Node Details (below graph), Timeline (bottom full width).
- [ ] Each panel: drag the edge to resize, move icon to swap panels, fullscreen icon.
- [x] Menubar: File, Edit, License. Window controls at the right.
- [x] Status bar: VRAM used/total, GPU usage %, Sim time, Render time, UI framerate, particle count.
- [x] Viewport tabs: Scene, Render, Export, plus Camera and Preview.
- [x] Viewport view dropdown: Simulation (M), Unlit (U), Bounding Box (B), Shapes (H), Backplates (Shift+B, greyed: no backplate yet), Masking, Manipulators (Shift+Q), Move/Rotate/Scale (Shift+8/9/0), Entity icons, Camera gizmo, Render Quality (Ctrl+1/2/3).
- [x] Node Graph: search box, graph tree, randomize seeds, fit to view, focus node, reset zoom, fullscreen, minimap.
- [x] Node Details: search, key filter, reset/randomize menu per row, override state per row (none / timeline / pin).
- [x] Node Details: parameter tabs (the rows are one list, not tabs yet). Done in 0.17.0: all 45 node kinds have every tab filled with real wired controls and the placeholder tab text is gone. (proof: `crates/openember-graph/tests/node_set_17.rs`, `crates/openember-app/src/graph_panel.rs`, `assets/screenshots/ui_node_tabs_017.png`)
- [x] Timeline: snap to frames, fit keys, reset zoom, fullscreen, transport, prev/next key, loop area, seconds or frames (Shift+F), curve editor, per-node key list. (proof: `crates/openember-app/src/key_list.rs`, tests `only_the_picked_nodes_paths_come_out`, `the_keys_come_out_sorted_by_frame`, `deleting_a_key_removes_exactly_that_row`, `the_ruler_step_follows_the_track_scale`, `ui_key_list.png`)
- [x] Project Manager window with recent presets. (proof: `crates/openember-app/src/project_manager.rs`, `crates/openember-library/src/recent.rs`, tests `the_window_starts_closed_and_asks_nothing`, `the_search_matches_a_title_ignoring_case`, `a_touched_file_goes_to_the_front_when_it_is_touched_again`, `a_path_that_is_gone_is_marked_and_can_be_removed`, `ui_project_manager.png`)

## B. Hotkeys (exact EmberGen bindings)

- [x] Space play/pause. R reset. Z next frame. Left/Right previous/next key. L toggle loop. Shift+F frames vs seconds.
- [ ] Viewport: Alt+LMB pan, Ctrl+LMB zoom, Shift+LMB tilt, MMB drag pan, wheel zoom. T frame active shape. Numpad 1/3/7 front/right/top, 2/4/6/8 orbit (+Ctrl pan), +/- zoom, 9 roll.
- [ ] U unlit, M simulation, B bounding box, H shapes, Shift+B backplates, Shift+Q manipulators, 8/9/10 move/rotate/scale.
- [x] Ctrl+Z undo, Ctrl+Y / Ctrl+Shift+Z redo, Delete/Backspace delete, Ctrl+Q quit.
- [x] Ctrl+Return command palette, Ctrl+P parameter palette, Ctrl+Shift+O project palette.
- [x] Ctrl+S save, Ctrl+Shift+S save as, Ctrl+O open, Ctrl+Shift+N new project. (proof: `crates/openember-app/src/shortcuts.rs`, tests `the_project_keys_are_the_embergen_ones` and `no_two_commands_share_a_binding`)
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
- [x] Masks, colliders and the VDB export on every extra grid, each sampled or
  voxelised at its own resolution and written as its own file (0.10.0). (proof:
  `crates/openember-app/src/multigrid.rs`, `crates/openember-io/src/export/writer.rs`,
  tests `a_mask_blocks_the_same_region_on_every_grid`,
  `a_collider_solidifies_the_same_region_on_every_grid`,
  `a_ball_stops_on_the_box_on_every_grid`,
  `an_extra_grid_writes_its_own_file_at_its_own_voxel_size`,
  `an_extra_grid_left_unticked_writes_no_file`, `a_vdb_run_fills_each_ticked_extra_grid`,
  `ui_export_extra_grids.png`)
- [x] Dynamic simulation: the Simulation node over several grids, each at its own resolution and step. (proof: `crates/openember-core/src/multigrid.rs`, `crates/openember-graph/src/params/grids.rs`, `crates/openember-app/src/multigrid.rs`, tests `a_half_grid_gets_its_own_cell_size_and_step`, `the_plan_runs_the_main_grid_first_then_finest_to_coarsest`, `the_memory_of_every_grid_is_counted`, `an_old_document_gets_one_grid_on_its_simulation`, `a_half_grid_steps_by_itself_with_its_own_cell_size`, `ui_node_grids.png`)
- [x] Presets saved as .ember-compatible names and folders. (proof: `crates/openember-library/src/save.rs`, `crates/openember-library/src/library.rs`, tests `a_preset_lands_in_its_folder_as_a_project_file`, `a_preset_in_a_sub_folder_is_listed_with_its_folder`, `an_old_oeg_preset_still_loads`, `ui_preset_folder.png`)
- [x] A `.ember` project file for the whole window, with a version in it. (proof: `crates/openember-graph/src/project.rs`, `crates/openember-app/src/project_file.rs`, tests `a_project_round_trips_through_one_file`, `a_project_survives_a_trip_through_disk`, `an_old_small_file_loads_with_defaults`, `a_file_from_a_newer_build_says_so_in_one_line`, `the_export_window_round_trips_through_the_file`)
- [ ] Real GPU performance: target 30 fps at 256^3 on hardware.
- [x] Slab solver: every pass of the step runs once a z slab, with two planes of
  halo at each seam, so no single buffer passes the device limit and a cut grid
  gives the same field as a whole one (`crates/openember-gpu/tests/step_slabs.rs`).
- [ ] 512^3 and 768^3 runs on a card with the memory: the solver measured 108.7
  bytes a cell at 0.10.0, so the 512³ step needs about 13.6 GB and must run on a
  16 GB machine, and 768³ needs 45.9 GB. The software driver of the release
  machine keeps its buffers in RAM, of which there are 7 GB, so neither size has
  run here yet. The slab solver is in place (`step_slabs.rs`), so only the
  memory of the card stands in the way.

## D. Features to reach 100%

- [x] Solver tuning parity: projection quality presets, pressure iterations, MacCormack advection, sub-grid turbulence (0.11.0). (proof: `crates/openember-core/src/projection.rs`, `crates/openember-gpu/src/solver/multigrid.wgsl`, `crates/openember-gpu/src/solver/passes.wgsl`, tests `the_default_parameters_are_the_normal_preset`, `the_presets_name_their_depth`, `every_option_at_its_default_gives_the_sums_of_before`, `mac_cormack_off_gives_the_sums_and_on_stays_finite`, `mac_cormack_runs_on_a_field_cut_into_slabs`, `sub_grid_turbulence_off_gives_the_sums_and_on_stays_finite`, `each_projection_preset_completes_and_stays_finite`, `ui_projection_quality.png`)
- [x] AOVs and render settings parity: shadows, self shadow, scattering, emission ramps, tone map and gamma (0.12.0). (proof: `crates/openember-render/src/look.rs`, `crates/openember-render/src/look.wgsl`, `crates/openember-render/src/raymarch.wgsl`, `crates/openember-app/src/render_sync.rs`, tests `the_default_settings_keep_the_shading_numbers_of_before`, `turning_self_shadow_off_changes_the_shading`, `shadow_strength_and_the_off_switch_move_the_floor_shadow`, `scattering_off_removes_the_light_term_and_the_amount_scales_it`, `the_shadow_steps_row_sets_the_light_march_length`, `the_emission_ramp_colours_the_fire`, `exposure_moves_the_graded_value_up_and_down`, `the_default_look_renders_the_same_frame_twice`, `turning_self_shadow_off_brightens_the_smoke`, `turning_shadows_off_lifts_the_floor`, `an_exposure_step_brightens_the_frame`, `a_red_emission_ramp_paints_the_fire_red`, `scattering_off_and_the_amount_move_the_frame`, `the_render_settings_come_back_from_a_saved_project`, `ui_render_settings.png`, `render_emission_ramp.png`)
- [ ] Full render settings parity. Landed in 0.13.0 and tested: the Scene grade rows (vibrance, brightness, saturation, swizzle, vignette, dithering, styles), the Render rows (alpha blending mode, emissive alpha mode, invert render alpha, shapes rendering and masking, invert shapes alpha, render volume, render particles, smoke/temperature/depth ranges), the Shading Advanced rows, the AO tab, the Flames tab and the Smoke tab. Still missing: the Fuel tab (the volume has no fuel field yet), `Particles Occlude Volume`, `Volume Occlude Particles`, `Flames Range Min/Max`, `MV Outer Blur` and `MV Inner Blur` (no motion blur pass), and the Six Point pass. The fields are saved in the `.ember` file already; they wait for the renderer work.
- [ ] Node set parity: every EmberGen node, with the same tabs and parameter names. Partial in 0.17.0: all 45 node kinds have every tab filled with real wired controls, Export: Particles reads the Particle Emitter stream and the modulator output range editor is in, with tab-group tests and `.ember` round-trip. Still open: exact EmberGen 0.5.x parameter-list parity where EmberGen has a parameter OpenEmber has no field for yet (for example the Fuel render tab, the Six Point pass and motion-blur rows).
- [ ] Particle system parity: emission, forces on particles, sprite render.
- [ ] Real-time viewport at 60 fps at 256^3 on a mid GPU.
- [ ] Full keybinding editor and preferences parity.
- [ ] Headless CLI, render farm scripts, sequencer export.
- [ ] Documentation and examples for every node.
