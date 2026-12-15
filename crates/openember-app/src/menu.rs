//! The app menu bar and the path dialog for file actions.

use egui::{RichText, Ui};

use crate::app::{DialogKind, MenuState};

/// The menubar of the window: File, Edit and License, then the message line
/// and the window buttons at the far right.
#[allow(clippy::too_many_arguments)]
pub(crate) fn menu_bar(
    ui: &mut Ui,
    menu: &mut MenuState,
    library_open: &mut bool,
    shortcuts_open: &mut bool,
    preferences_open: &mut bool,
    variations_open: &mut bool,
    keys: &crate::shortcuts::KeyMap,
    default_project_folder: &str,
) {
    use crate::shortcuts::{Command, tip};
    ui.horizontal(|ui| {
        ui.menu_button("File", |ui| {
            if ui
                .button("New project")
                .on_hover_text(tip(keys, Command::NewProject, "start a new project"))
                .clicked()
            {
                menu.pending = Some(crate::app::MenuAction::NewProject);
                ui.close();
            }
            if ui
                .button("Open project…")
                .on_hover_text(tip(keys, Command::OpenProject, "open a .ember project"))
                .clicked()
            {
                menu.open_in(DialogKind::OpenProject, default_project_folder);
                ui.close();
            }
            if ui
                .button("Save project…")
                .on_hover_text(tip(keys, Command::SaveProject, "save the whole project"))
                .clicked()
            {
                menu.open_in(DialogKind::SaveProject, default_project_folder);
                ui.close();
            }
            if ui
                .button("Project manager…")
                .on_hover_text("recent projects and presets, in one window")
                .clicked()
            {
                menu.pending = Some(crate::app::MenuAction::OpenManager);
                ui.close();
            }
            if ui
                .button("Open scene (.json)…")
                .on_hover_text("a scene file from before 0.6.0")
                .clicked()
            {
                menu.open(DialogKind::OpenScene);
                ui.close();
            }
            if ui.button("Save as preset…").clicked() {
                menu.pending = Some(crate::app::MenuAction::SavePreset);
                ui.close();
            }
            if ui.button("Export VDB…").clicked() {
                menu.open(DialogKind::ExportVdb);
                ui.close();
            }
            if ui
                .button("Export variations…")
                .on_hover_text("a list of variations, each into its own folder")
                .clicked()
            {
                *variations_open = true;
                ui.close();
            }
            ui.menu_button("Open preset", |ui| {
                for name in openember_io::PRESET_NAMES {
                    if ui.button(name).clicked() {
                        menu.pending = Some(crate::app::MenuAction::LoadPreset(name));
                        ui.close();
                    }
                }
                ui.separator();
                for name in openember_graph::presets::GRAPH_PRESET_NAMES {
                    if ui.button(name).clicked() {
                        menu.pending = Some(crate::app::MenuAction::LoadGraphPreset(name));
                        ui.close();
                    }
                }
            });
            ui.separator();
            theme_toggle(ui);
            if ui
                .button("Quit")
                .on_hover_text(tip(keys, Command::Quit, "quit OpenEmber"))
                .clicked()
            {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("Edit", |ui| {
            if ui.button("Undo").clicked() {
                menu.pending = Some(crate::app::MenuAction::Undo);
                ui.close();
            }
            if ui.button("Redo").clicked() {
                menu.pending = Some(crate::app::MenuAction::Redo);
                ui.close();
            }
            ui.separator();
            if ui.button("Keybindings…").clicked() {
                *shortcuts_open = true;
                ui.close();
            }
            if ui.button("Preferences…").clicked() {
                *preferences_open = true;
                ui.close();
            }
        });
        ui.menu_button("License", |ui| {
            ui.label(RichText::new("Meridian interface, MIT licence").small());
            ui.label(RichText::new(format!("OpenEmber {}", env!("CARGO_PKG_VERSION"))).small());
            ui.separator();
            if ui.button("Preset library…").clicked() {
                *library_open = true;
                ui.close();
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if window_button(ui, "✕", "close the window") {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if window_button(ui, "□", "fill the screen") {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            }
            if window_button(ui, "-", "shrink the window") {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            ui.add_space(4.0);
            if let Some(message) = &menu.message {
                ui.label(
                    RichText::new(message)
                        .size(openember_ui::theme::FONT_SMALL)
                        .color(openember_ui::theme::muted()),
                );
            }
        });
    });
}

/// One of the three window buttons at the top right.
fn window_button(ui: &mut Ui, glyph: &str, tip: &str) -> bool {
    use openember_ui::theme;
    ui.add(
        egui::Button::new(
            RichText::new(glyph)
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        )
        .frame(false)
        .min_size(egui::vec2(20.0, 18.0)),
    )
    .on_hover_text(tip)
    .clicked()
}

/// The light theme switch. It starts off, so the app opens dark.
fn theme_toggle(ui: &mut Ui) {
    use openember_ui::theme;
    let mut light = theme::light_mode();
    if ui
        .checkbox(&mut light, "Light")
        .on_hover_text("Switch the interface between the dark and light palettes")
        .changed()
    {
        theme::set_light_mode(light);
        let context = ui.ctx();
        context.set_theme(if light {
            egui::ThemePreference::Light
        } else {
            egui::ThemePreference::Dark
        });
        context.set_style_of(egui::Theme::Light, theme::light_style());
        context.request_repaint();
    }
}

pub(crate) fn menu_dialog(context: &egui::Context, menu: &mut MenuState) {
    let Some(kind) = menu.dialog else {
        return;
    };
    let mut open = true;
    let mut confirm = false;
    let mut cancel = false;
    egui::Window::new(kind.title())
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(context, |ui| {
            ui.label("Path");
            ui.text_edit_singleline(&mut menu.path);
            ui.horizontal(|ui| {
                confirm = ui.button("OK").clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
    if confirm && !menu.path.trim().is_empty() {
        menu.pending = Some(kind.action(menu.path.trim().into()));
        menu.dialog = None;
    } else if cancel || !open {
        menu.dialog = None;
    }
}
