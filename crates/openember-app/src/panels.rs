//! The window: menubar, the four panels, the dividers and the status bar.
//!
//! The layout is the EmberGen one: the node graph and the node info on the
//! left, the viewport on the right, the timeline editor across the bottom and
//! the status bar at the very bottom. Panel sizes come from
//! [`crate::layout::Layout`], which the settings file keeps.

use egui::{Rect, RichText, Ui, pos2, vec2};

use crate::app::{AppError, DrawOut, InfoTab, State, ViewMode, ViewportTab};
use crate::layout::Pane;
use crate::menu::{menu_bar, menu_dialog};
use openember_ui::theme;

impl State {
    pub(crate) fn draw_ui(&mut self, ui: &mut egui::Ui) -> DrawOut {
        let adapter_name = self.adapter_name.clone();
        // The status figures are read before the fields are borrowed one by one.
        let cells = self.grid.cell_count() as u64;
        let facts = crate::layout::StatusFacts {
            vram_used: Some(cells * 4 * 6),
            vram_total: None,
            gpu_percent: None,
            sim_ms: (self.ui.step_ms > 0.0).then_some(self.ui.step_ms),
            render_ms: (self.stats.render_ms() > 0.0).then_some(self.stats.render_ms()),
            ui_fps: (self.ui.frame_ms > 0.0).then(|| 1000.0 / self.ui.frame_ms),
            particles: Some(self.particle_count),
        };
        let stats_rows: Vec<String> = if self.show_stats {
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
        let theme = self.theme;
        let menu = &mut self.menu;
        let ui_state = &mut self.ui;
        let document = &mut self.document;
        let pass = &mut self.pass;
        let export = &mut self.export;
        let selected_node = &mut self.selected_node;
        let canvas = &mut self.canvas;
        let mode = &mut self.mode;
        let needs_fit = std::mem::take(&mut self.canvas_needs_fit);
        let fit_request = &mut self.canvas_needs_fit;
        let timeline_ui = &mut self.timeline_ui;
        let library = &mut self.library;
        let shortcuts = &mut self.shortcuts;
        let mut shortcuts_open = shortcuts.open;
        let keys = &self.keys;
        let layout = &mut self.layout;
        let info_tab = &mut self.info_tab;
        let viewport_tab = &mut self.viewport_tab;
        let mut layout_changed = false;
        let mut ui_output = openember_ui::UiOutput::default();
        let graph_rect = &mut self.graph_rect;

        egui::Panel::top("openember_menu")
            .frame(
                egui::Frame::new()
                    .fill(theme::surface())
                    .stroke(egui::Stroke::new(1.0, theme::line())),
            )
            .show(ui, |ui| {
                menu_bar(ui, menu, &mut library.open, &mut shortcuts_open, keys);
            });
        crate::status_bar::bar(ui, &facts);

        let body = ui.available_rect_before_wrap();
        if body.width() < 4.0 || body.height() < 4.0 {
            return DrawOut::default();
        }
        let _ = ui.allocate_rect(body, egui::Sense::hover());
        let frame = layout.frame(body);

        // A divider drag moves one split. The rects are worked out again on the
        // next frame, so the panels follow the pointer.
        if frame.graph.width() > 1.0 && frame.info.height() > 1.0 {
            let column =
                Rect::from_min_max(frame.graph.min, pos2(frame.graph.max.x, frame.info.max.y));
            let strip = Rect::from_min_max(
                pos2(
                    column.min.x,
                    frame.graph.max.y - crate::layout::HANDLE * 0.5,
                ),
                pos2(
                    column.max.x,
                    frame.graph.max.y + crate::layout::HANDLE * 0.5,
                ),
            );
            layout_changed |= vertical_divider(ui, strip, "openember_split_rows", |dy| {
                layout.drag_rows(column, dy)
            });
        }
        if frame.graph.height() > 1.0 && frame.viewport.width() > 1.0 {
            let column = frame.graph.width() + crate::layout::HANDLE;
            let strip = Rect::from_min_max(
                pos2(frame.graph.max.x - crate::layout::HANDLE * 0.5, body.min.y),
                pos2(
                    frame.graph.max.x + crate::layout::HANDLE * 0.5,
                    frame.timeline.min.y,
                ),
            );
            let _ = column;
            layout_changed |= horizontal_divider(ui, strip, "openember_split_columns", |dx| {
                layout.drag_columns(
                    Rect::from_min_max(body.min, pos2(body.max.x, frame.timeline.min.y)),
                    dx,
                )
            });
        }
        if frame.timeline.height() > 1.0 {
            let strip = Rect::from_min_max(
                pos2(
                    body.min.x,
                    frame.timeline.min.y - crate::layout::HANDLE * 0.5,
                ),
                pos2(
                    body.max.x,
                    frame.timeline.min.y + crate::layout::HANDLE * 0.5,
                ),
            );
            layout_changed |= vertical_divider(ui, strip, "openember_split_timeline", |dy| {
                layout.drag_timeline(body, -dy)
            });
        }

        // The hairlines between the panels.
        let ink = egui::Stroke::new(1.0, theme::line());
        if frame.graph.width() > 1.0 {
            ui.painter().vline(frame.graph.max.x, body.y_range(), ink);
        }
        if frame.graph.height() > 1.0 && frame.info.height() > 1.0 {
            ui.painter()
                .hline(frame.graph.x_range(), frame.info.min.y, ink);
        }
        if frame.timeline.height() > 1.0 && frame.timeline.min.y > body.min.y {
            ui.painter()
                .hline(body.x_range(), frame.timeline.min.y, ink);
        }

        // The node graph.
        let mut graph_changed = false;
        if frame.graph.width() > 1.0 && frame.graph.height() > 1.0 {
            ui.painter()
                .rect_filled(frame.graph, 0.0, theme::surface_2());
            let (head, rest) = split_header(frame.graph);
            if panel_header(ui, head, "Node Graph", Pane::Graph, layout) {
                layout_changed = true;
            }
            let mut child = child(ui, rest);
            canvas.show(&mut child, rest, document);
            if let Some(id) = canvas.selected() {
                *selected_node = Some(id);
            }
            // The graph is framed once, and again whenever the panel changes
            // size, so a dragged divider never leaves a node outside the view.
            if needs_fit || std::mem::take(fit_request) || *graph_rect != Some(rest) {
                canvas.fit(rest, &document.graph);
                *graph_rect = Some(rest);
            }
        }

        // The node info.
        if frame.info.width() > 1.0 && frame.info.height() > 1.0 {
            ui.painter().rect_filled(frame.info, 0.0, theme::surface());
            let (head, after_head) = split_header(frame.info);
            if panel_header(ui, head, "Node Info", Pane::NodeInfo, layout) {
                layout_changed = true;
            }
            let (tabs, rows) = split_header(after_head);
            let mut tab_ui = child(ui, tabs);
            tab_ui.add_space(4.0);
            info_tabs(&mut tab_ui, info_tab);
            let mut child = child(ui, rows);
            match info_tab {
                InfoTab::Properties => {
                    // The scene groups first, with a section header each, then
                    // the rows of the selected node.
                    openember_ui::node_info(&mut child, ui_state);
                    child.separator();
                    crate::graph_panel::inspector(
                        &mut child,
                        document,
                        theme,
                        selected_node,
                        ui_state,
                    );
                }
                InfoTab::Stats => {
                    child.add_space(4.0);
                    for line in &stats_rows {
                        child.label(
                            RichText::new(line)
                                .size(theme::FONT_SMALL)
                                .color(theme::muted()),
                        );
                    }
                    if stats_rows.is_empty() {
                        child.label(
                            RichText::new("press F1 to measure the frame")
                                .size(theme::FONT_SMALL)
                                .color(theme::faint()),
                        );
                    }
                    child.add_space(4.0);
                    child.label(
                        RichText::new(format!("GPU: {adapter_name}"))
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                }
            }
        }

        // The viewport, with its tab row.
        let mut pass_changed = false;
        if frame.viewport.width() > 1.0 && frame.viewport.height() > 1.0 {
            let (head, rest) = split_header(frame.viewport);
            ui.painter().rect_filled(head, 0.0, theme::surface());
            let mut head_ui = child(ui, head);
            head_ui.horizontal(|ui| {
                ui.add_space(6.0);
                viewport_tabs(ui, viewport_tab, &mut library.open, &mut *export, document);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(6.0);
                    if handle_icon(ui) {
                        layout.maximized = if layout.maximized == Some(Pane::Viewport) {
                            None
                        } else {
                            Some(Pane::Viewport)
                        };
                        layout_changed = true;
                    }
                });
            });
            ui.painter().hline(
                rest.x_range(),
                head.max.y,
                egui::Stroke::new(1.0, theme::line()),
            );
            ui_output.viewport = rest;
            if *mode == ViewMode::Viewport {
                pass_changed = crate::viewport_bar::bar(ui, rest, pass);
                crate::viewport_bar::corner(ui, rest, *pass, "");
                if ui.input(|input| input.key_pressed(egui::Key::F1)) {
                    self.show_stats = !self.show_stats;
                }
                if !stats_rows.is_empty() {
                    crate::stats_overlay::chip(ui, rest, &stats_rows);
                }
                if crate::viewport_bar::library_button(ui, rest) {
                    library.open = true;
                }
                let aspect = (rest.width() / rest.height().max(1.0)).max(0.1);
                let ask = crate::camera_bar::bar(ui, rest, ui_state.auto_orbit, keys);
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
        }

        // The timeline editor across the bottom.
        let mut timeline_actions = Vec::new();
        if frame.timeline.width() > 1.0 && frame.timeline.height() > 1.0 {
            ui.painter()
                .rect_filled(frame.timeline, 0.0, theme::surface());
            let keyed_paths: &[&'static str] = match selected_node {
                Some(id) => document
                    .graph
                    .node(*id)
                    .map(|node| crate::keyed_params::paths_for(&node.kind))
                    .unwrap_or(&[]),
                None => &[],
            };
            let notes = midi_notes(document);
            // One group per node, one row per keyable parameter of that node.
            let mut groups: Vec<(String, Vec<&'static str>)> = Vec::new();
            for node in document.graph.nodes() {
                let paths = crate::keyed_params::paths_for(&node.kind);
                if !paths.is_empty() {
                    groups.push((node.name.clone(), paths.to_vec()));
                }
            }
            let mut child = child(ui, frame.timeline);
            timeline_actions = crate::timeline_bar::editor(
                &mut child,
                frame.timeline,
                &mut document.timeline,
                ui_state.frame,
                ui_state.playing,
                timeline_ui,
                &groups,
                crate::timeline_bar::Rail {
                    selected: keyed_paths,
                    notes: &notes,
                },
                keys,
            );
            if timeline_actions.contains(&crate::timeline_bar::Action::Maximize) {
                layout.maximized = if layout.maximized == Some(Pane::Timeline) {
                    None
                } else {
                    Some(Pane::Timeline)
                };
                layout_changed = true;
                timeline_actions.retain(|action| *action != crate::timeline_bar::Action::Maximize);
            }
        }

        // The floating windows.
        crate::curve_editor::window(
            ui,
            &mut timeline_ui.curve_open,
            &mut document.timeline,
            ui_state.frame as u32,
        );
        let export_changed = export.show(ui, document);
        let library_actions = crate::library_view::window(ui, library);
        shortcuts.open |= shortcuts_open;
        let keys_changed = crate::shortcuts::window(ui.ctx(), shortcuts, &mut self.keys);
        menu_dialog(ui.ctx(), menu);
        if layout_changed {
            self.save_layout();
        }
        ui_output.step = false;
        let _ = graph_changed;
        graph_changed |= false;

        DrawOut {
            ui_output,
            timeline_actions,
            library_actions,
            pass_changed,
            graph_changed: graph_changed || export_changed,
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

    /// Writes the split sizes into the settings file.
    pub(crate) fn save_layout(&mut self) {
        self.library.settings.splits = self.layout.to_settings();
        self.library.save_settings();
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
        self.ui.cells_per_s = self.timing.cells_per_s(self.grid.cell_count() as u64);
    }

    /// One line of the measured timings, for a capture or a script.
    pub(crate) fn timing_line(&self) -> String {
        let substeps = self.ui.sim.substeps;
        let quality = openember_graph::Quality::from_settings(self.ui.resolution.size(), substeps)
            .map(|quality| quality.label().to_ascii_lowercase())
            .unwrap_or_else(|| "custom".to_string());
        format!(
            "{quality} · {}³ · {substeps} substeps · step {:.1} ms · frame {:.1} ms · {:.2} Mcell/s",
            self.grid.size[0],
            self.ui.step_ms,
            self.ui.frame_ms,
            self.ui.cells_per_s / 1.0e6
        )
    }
}

/// A child ui that draws only inside `rect`.
fn child(ui: &mut Ui, rect: Rect) -> Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    child
}

/// The header strip of a panel and the body under it.
fn split_header(rect: Rect) -> (Rect, Rect) {
    let height = crate::layout::HEADER.min(rect.height());
    let head = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + height));
    let rest = Rect::from_min_max(pos2(rect.min.x, head.max.y), rect.max);
    (head, rest)
}

/// Draws a panel header with its fill-the-window handle. True when the handle
/// was clicked.
fn panel_header(
    ui: &mut Ui,
    rect: Rect,
    title: &str,
    pane: Pane,
    layout: &mut crate::layout::Layout,
) -> bool {
    let mut clicked = false;
    let mut child = child(ui, rect.shrink2(vec2(4.0, 0.0)));
    child.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if handle_icon(ui) {
            clicked = true;
        }
        ui.label(
            RichText::new(title)
                .size(theme::FONT_LABEL)
                .color(theme::text()),
        );
    });
    if clicked {
        layout.maximized = if layout.maximized == Some(pane) {
            None
        } else {
            Some(pane)
        };
    }
    clicked
}

/// The small handle at the top left of a panel. A click fills the window with
/// that panel. The icon is painted, so it shows with any font.
pub(crate) fn handle_icon(ui: &mut Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::click());
    let ink = if response.hovered() {
        theme::text()
    } else {
        theme::muted()
    };
    let painter = ui.painter();
    let small = Rect::from_min_size(rect.min + vec2(4.0, 7.0), vec2(6.0, 6.0));
    let big = Rect::from_min_size(rect.min + vec2(6.0, 3.0), vec2(6.0, 9.0));
    painter.rect_stroke(
        small,
        1.0,
        egui::Stroke::new(1.0, ink),
        egui::StrokeKind::Inside,
    );
    painter.rect_stroke(
        big,
        1.0,
        egui::Stroke::new(1.0, ink),
        egui::StrokeKind::Inside,
    );
    response
        .on_hover_text("fill the window with this panel")
        .clicked()
}

/// The tab row of the node info panel.
fn info_tabs(ui: &mut Ui, tab: &mut InfoTab) {
    ui.horizontal(|ui| {
        for option in InfoTab::ALL {
            let active = *tab == option;
            let text = RichText::new(option.label())
                .size(theme::FONT_SMALL)
                .color(if active {
                    theme::text()
                } else {
                    theme::muted()
                });
            if ui.selectable_label(active, text).clicked() {
                *tab = option;
            }
        }
    });
}

/// The tab row of the viewport: Scene, Render and Export.
fn viewport_tabs(
    ui: &mut Ui,
    tab: &mut ViewportTab,
    library_open: &mut bool,
    export: &mut crate::export_panel::ExportPanel,
    document: &mut openember_graph::Document,
) {
    let _ = library_open;
    for option in ViewportTab::ALL {
        let active = *tab == option;
        let text = RichText::new(option.label())
            .size(theme::FONT_LABEL)
            .color(if active {
                theme::text()
            } else {
                theme::muted()
            });
        let response = ui.selectable_label(active, text);
        if response.clicked() {
            *tab = option;
            if option == ViewportTab::Export {
                export.open_at(&document.timeline, document);
            }
        }
        if active {
            // A short underline marks the tab that is showing.
            let underline = Rect::from_min_max(
                pos2(response.rect.min.x, response.rect.max.y - 2.0),
                pos2(response.rect.max.x, response.rect.max.y),
            );
            ui.painter().rect_filled(underline, 0.0, theme::accent());
        }
    }
}

/// A divider the pointer drags left and right. True when it moved.
fn horizontal_divider(ui: &mut Ui, rect: Rect, id: &str, mut apply: impl FnMut(f32)) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(id), egui::Sense::drag());
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if response.dragged() {
        apply(response.drag_delta().x);
        return true;
    }
    false
}

/// A divider the pointer drags up and down. True when it moved.
fn vertical_divider(ui: &mut Ui, rect: Rect, id: &str, mut apply: impl FnMut(f32)) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(id), egui::Sense::drag());
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if response.dragged() {
        apply(response.drag_delta().y);
        return true;
    }
    false
}

/// The MIDI notes of the document as (start frame, end frame, channel), for
/// the blocks above the track.
fn midi_notes(document: &openember_graph::Document) -> Vec<(u32, u32, u8)> {
    document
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
        .unwrap_or_default()
}
