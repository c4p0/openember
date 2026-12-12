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
        let timeline_ui = &mut self.timeline_ui;
        let library = &mut self.library;
        egui::Panel::top("openember_menu").show(ui, |ui| {
            ui.horizontal(|ui| {
                menu_bar(ui, menu, &mut library.open);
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
                        export.open_at(&document.timeline);
                    }
                });
            });
        });
        let timeline_actions = crate::timeline_bar::bar(
            ui,
            &mut document.timeline,
            ui_state.frame,
            ui_state.playing,
            timeline_ui,
        );
        crate::curve_editor::window(
            ui,
            &mut timeline_ui.curve_open,
            &mut document.timeline,
            ui_state.frame as u32,
        );
        let force_changed = graph_panel(ui, document, theme, selected_node, ui_state);
        let ui_output = openember_ui::show(ui, ui_state, &adapter_name);
        if *mode == ViewMode::Viewport {
            pass_changed = crate::viewport_bar::bar(ui, ui_output.viewport, pass);
            crate::viewport_bar::corner(ui, ui_output.viewport, *pass, "");
            if crate::viewport_bar::library_button(ui, ui_output.viewport) {
                library.open = true;
            }
            let viewport = ui_output.viewport;
            let aspect = (viewport.width() / viewport.height().max(1.0)).max(0.1);
            let ask = crate::camera_bar::bar(ui, viewport, ui_state.auto_orbit);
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
        export.show(ui, document);
        let library_actions = crate::library_view::window(ui, library);
        menu_dialog(ui.ctx(), menu);
        DrawOut {
            ui_output,
            timeline_actions,
            library_actions,
            pass_changed,
            graph_changed: force_changed,
        }
    }

    pub(crate) fn apply_draw(&mut self, out: DrawOut) -> Result<(), AppError> {
        let DrawOut {
            ui_output,
            timeline_actions,
            library_actions,
            pass_changed,
            graph_changed,
        } = out;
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
        Ok(())
    }
}
