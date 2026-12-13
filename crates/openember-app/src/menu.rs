//! The app menu bar and the path dialog for file actions.

use egui::Ui;
use openember_graph::presets::GRAPH_PRESET_NAMES;
use openember_io::PRESET_NAMES;

use crate::app::{DialogKind, MenuState};

pub(crate) fn menu_bar(
    ui: &mut Ui,
    menu: &mut MenuState,
    library_open: &mut bool,
    shortcuts_open: &mut bool,
    keys: &crate::shortcuts::KeyMap,
) {
    use crate::shortcuts::{Command, tip};
    ui.horizontal(|ui| {
        ui.menu_button("File", |ui| {
            if ui.button("Save scene…").clicked() {
                menu.open(DialogKind::SaveScene);
                ui.close();
            }
            if ui.button("Open scene…").clicked() {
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
            ui.separator();
            if ui
                .button("Quit")
                .on_hover_text(tip(keys, Command::Quit, "quit OpenEmber"))
                .clicked()
            {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("Settings", |ui| {
            if ui.button("Shortcuts…").clicked() {
                *shortcuts_open = true;
                ui.close();
            }
        });
        ui.menu_button("Presets", |ui| {
            for name in PRESET_NAMES {
                if ui.button(name).clicked() {
                    menu.pending = Some(crate::app::MenuAction::LoadPreset(name));
                    ui.close();
                }
            }
            ui.separator();
            for name in GRAPH_PRESET_NAMES {
                if ui.button(name).clicked() {
                    menu.pending = Some(crate::app::MenuAction::LoadGraphPreset(name));
                    ui.close();
                }
            }
        });
        if ui.button("Library").clicked() {
            *library_open = true;
        }
        ui.separator();
        theme_toggle(ui);
        if let Some(message) = &menu.message {
            ui.separator();
            ui.label(message);
        }
    });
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
