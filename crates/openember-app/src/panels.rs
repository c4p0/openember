//! The frame's panels: what one drawn frame shows and what it asked for.

use crate::app::{AppError, DrawOut, State, ViewMode};
use crate::graph_panel::graph_panel;
use crate::menu::{menu_bar, menu_dialog};

impl State {
    pub(crate) fn draw_ui(&mut self, ui: &mut egui::Ui) -> DrawOut {
        let adapter_name = self.adapter_name.clone();
        let menu = &mut self.menu;
        let ui_state = &mut self.ui;
        let document = &mut self.document;
        let pass = &mut self.pass;
        let export = &mut self.export;
        let theme = self.theme;
        let selected_node = &mut self.selected_node;
        let canvas = &mut self.canvas;
        let mode = &mut self.mode;
        let needs_fit = std::mem::take(&mut self.canvas_needs_fit);
        let fit_request = &mut self.canvas_needs_fit;
        let mut pass_changed = false;
        // The stats rows are built before the fields are borrowed one by one,
        // so the chip can draw in this pass and a capture shows it too.
        let stats_rows: Vec<String> = if self.show_stats {
            let cells = self.grid.cell_count() as u64;
            crate::stats_overlay::lines(
                &self.stats,
                &self.adaptive,
                crate::stats_overlay::Scene {
                    grid: self.grid.size[0],
                    picked: self.picked_resolution.size(),
                    particles: self.particle_count,
                    gpu_bytes: cells * 4 * 6,
                    slabs: self.solver.inject_plan().count,
                    slab_bytes: self.solver.inject_plan().bytes(24),
                },
            )
        } else {
            Vec::new()
        };
        let timeline_ui = &mut self.timeline_ui;
        let library = &mut self.library;
        let shortcuts = &mut self.shortcuts;
        let mut shortcuts_open = shortcuts.open;
        let keys = &self.keys;
        egui::Panel::top("openember_menu").show(ui, |ui| {
            ui.horizontal(|ui| {
                menu_bar(ui, menu, &mut library.open, &mut shortcuts_open, keys);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .selectable_label(*mode == ViewMode::Graph, "Graph")
                        .clicked()
                    {
                        *mode = ViewMode::Graph;
                        *fit_request = true;
                    }
                    if ui
                        .selectable_label(*mode == ViewMode::Viewport, "Viewport")
                        .clicked()
                    {
                        *mode = ViewMode::Viewport;
                    }
                    if openember_ui::theme::primary_button(ui, "Export").clicked() {
                        export.open_at(&document.timeline, document);
                    }
                });
            });
        });
        let keyed_paths: &[&'static str] = match selected_node {
            Some(id) => document
                .graph
                .node(*id)
                .map(|node| crate::keyed_params::paths_for(&node.kind))
                .unwrap_or(&[]),
            None => &[],
        };
        let notes: Vec<(u32, u32, u8)> = document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                openember_graph::NodeKind::MidiImport(params) if params.error.is_none() => {
                    Some(params.notes.clone())
                }
                _ => None,
            })
            .map(|notes| {
                let fps = document.timeline.fps.max(1) as f32;
                notes
                    .iter()
                    .map(|note| {
                        let start = (note.time * fps).round() as u32;
                        let end = ((note.time + note.length) * fps).ceil() as u32;
                        (start, end.max(start + 1), note.channel)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let timeline_actions = crate::timeline_bar::bar(
            ui,
            &mut document.timeline,
            ui_state.frame,
            ui_state.playing,
            timeline_ui,
            crate::timeline_bar::Rail {
                selected: keyed_paths,
                notes: &notes,
            },
            &self.keys,
        );
        crate::curve_editor::window(
            ui,
            &mut timeline_ui.curve_open,
            &mut document.timeline,
            ui_state.frame as u32,
        );
        let force_changed = graph_panel(ui, document, theme, selected_node, ui_state);
        let tips = openember_ui::KeyTips {
            play: crate::shortcuts::tip(
                &self.keys,
                crate::shortcuts::Command::PlayPause,
                "play or pause",
            ),
            step: crate::shortcuts::tip(
                &self.keys,
                crate::shortcuts::Command::NextFrame,
                "next frame",
            ),
        };
        let ui_output = openember_ui::show(ui, ui_state, &adapter_name, &tips);
        if *mode == ViewMode::Viewport {
            pass_changed = crate::viewport_bar::bar(ui, ui_output.viewport, pass);
            crate::viewport_bar::corner(ui, ui_output.viewport, *pass, "");
            if ui.input(|input| input.key_pressed(egui::Key::F1)) {
                self.show_stats = !self.show_stats;
            }
            if !stats_rows.is_empty() {
                crate::stats_overlay::chip(ui, ui_output.viewport, &stats_rows);
            }
            if crate::viewport_bar::library_button(ui, ui_output.viewport) {
                library.open = true;
            }
            let viewport = ui_output.viewport;
            let aspect = (viewport.width() / viewport.height().max(1.0)).max(0.1);
            let ask = crate::camera_bar::bar(ui, viewport, ui_state.auto_orbit, &self.keys);
            if ask.frame {
                ui_state.zoom = crate::camera::frame_zoom(self.grid, aspect);
            }
            if let Some(orbit) = ask.orbit {
                ui_state.auto_orbit = orbit;
            }
            if let Some(button) = ask.view {
                let (yaw, pitch, zoom) =
                    crate::camera::view(button, ui_state.resolution.grid(), aspect);
                ui_state.yaw = yaw;
                ui_state.pitch = pitch;
                ui_state.zoom = zoom;
            }
        }
        if *mode == ViewMode::Graph {
            let rect = ui_output.viewport;
            canvas.show(ui, rect, document);
            if needs_fit || std::mem::take(fit_request) {
                canvas.fit(rect, &document.graph);
            }
            if let Some(id) = canvas.selected() {
                *selected_node = Some(id);
            }
        }
        let export_changed = export.show(ui, document);
        let library_actions = crate::library_view::window(ui, library);
        shortcuts.open |= shortcuts_open;
        let keys_changed = crate::shortcuts::window(ui.ctx(), shortcuts, &mut self.keys);
        menu_dialog(ui.ctx(), menu);
        DrawOut {
            ui_output,
            timeline_actions,
            library_actions,
            pass_changed,
            graph_changed: force_changed || export_changed,
            keys_changed,
        }
    }

    pub(crate) fn apply_draw(&mut self, out: DrawOut) -> Result<(), AppError> {
        self.timing.tick_frame();
        let DrawOut {
            ui_output,
            timeline_actions,
            library_actions,
            pass_changed,
            graph_changed,
            keys_changed,
        } = out;
        if keys_changed {
            self.save_keys();
        }
        if pass_changed {
            self.document.graph.set_render_pass(self.pass.name());
        }
        self.apply_timeline_actions(timeline_actions);
        self.apply_library_actions(library_actions);
        self.library_save_dialog();

        self.graph_dirty |= self.canvas.edited || graph_changed;

        if let Some(action) = self.menu.pending.take() {
            self.menu.message = Some(match self.handle_menu(action) {
                Ok(message) => message,
                Err(message) => message,
            });
        }

        self.handle_shortcuts();

        if self.mode == ViewMode::Viewport && self.graph_dirty {
            // Back from the canvas: rebuild the solver from the edited graph.
            self.graph_dirty = false;
            if let Err(error) = self.apply_graph() {
                self.menu.message = Some(error);
            }
        }
        if self.ui.preset != self.applied_preset {
            self.rebuild()?;
        } else if self.ui.resolution != self.applied_resolution {
            self.resize_grid()?;
        }
        self.apply_keys();
        if self.ui.playing {
            if crate::timeline_seek::next_frame(self.ui.frame, &self.document.timeline).is_some() {
                self.step_once()?;
            } else {
                self.ui.playing = false;
            }
        } else if ui_output.step {
            self.step_once()?;
        }
        self.sync_simulation_node();
        self.publish_timing();
        Ok(())
    }

    /// Writes the resolution and the substeps into the Simulation node, so a
    /// saved scene carries the numbers the panel shows.
    pub(crate) fn sync_simulation_node(&mut self) {
        let cells = self.ui.resolution.size();
        let substeps = self.ui.sim.substeps;
        if self.document.graph.simulation_settings() != Some((cells, substeps)) {
            self.document.graph.set_resolution(cells);
            self.document.graph.set_substeps(substeps);
        }
    }

    /// Copies the measured timings into the panel state.
    pub(crate) fn publish_timing(&mut self) {
        self.ui.step_ms = self.timing.mean_step_ms();
        self.ui.max_step_ms = self.timing.max_step_ms();
        self.ui.frame_ms = self.timing.frame_ms();
        self.ui.cells_per_s = self.timing.cells_per_s(cells_of(&self.grid));
    }

    /// One line of the measured timings, for a capture or a script.
    pub(crate) fn timing_line(&self) -> String {
        let substeps = self.ui.sim.substeps;
        let quality = openember_graph::Quality::from_settings(self.ui.resolution.size(), substeps)
            .map(|quality| quality.label().to_ascii_lowercase())
            .unwrap_or_else(|| "custom".to_string());
        format!(
            "{quality} · {}³ · {substeps} substep{} · step {:.1} ms · frame {:.1} ms · {:.2} Mcell/s",
            self.grid.size[0],
            if substeps == 1 { "" } else { "s" },
            self.timing.mean_step_ms(),
            self.timing.frame_ms(),
            self.timing.cells_per_s(cells_of(&self.grid)) / 1.0e6,
        )
    }
}

/// Cells in the grid.
pub(crate) fn cells_of(grid: &openember_core::Grid) -> u64 {
    grid.size.iter().map(|n| u64::from(*n)).product()
}

#[cfg(test)]
mod tests {
    use crate::app::{Parts, ShotView, State};
    use openember_ui::Resolution;

    /// A headless state, or `None` when no GPU is present.
    fn headless() -> Option<State> {
        let gpu = openember_gpu::headless().ok()?;
        let parts = Parts {
            device: gpu.device,
            queue: gpu.queue,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            size: [64, 64],
            adapter_name: gpu.adapter_info.name,
            frame: None,
        };
        State::new_headless(parts, ShotView::Viewport).ok()
    }

    #[test]
    fn a_resolution_change_rebuilds_the_volume_with_the_new_cell_count() {
        let Some(mut state) = headless() else {
            return;
        };
        state.ui.resolution = Resolution::Small;
        state.resize_grid().expect("a rebuild");
        assert_eq!(
            state.grid.size,
            [48, 48, 48],
            "the volume follows the preset"
        );
        state.sync_simulation_node();
        assert_eq!(
            state
                .document
                .graph
                .simulation_settings()
                .map(|(cells, _)| cells),
            Some(48),
            "the Simulation node carries the resolution"
        );
    }

    #[test]
    fn a_substep_change_reaches_the_solver_and_the_document() {
        let Some(mut state) = headless() else {
            return;
        };
        state.ui.sim.substeps = 4;
        state.sync_simulation_node();
        assert_eq!(state.ui.sim.substeps, 4);
        assert_eq!(
            state
                .document
                .graph
                .simulation_settings()
                .map(|(_, steps)| steps),
            Some(4),
            "the Simulation node carries the substeps"
        );
    }
}
