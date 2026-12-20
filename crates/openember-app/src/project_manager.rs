//! The Project manager window: recent projects and recent presets as cards.
//!
//! It reads the recent store, marks a file that is gone, and asks before it
//! removes one. The cards use the same frame as the library card, so the window
//! has the Primer look without a second card style.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::{Align, Layout, RichText, Sense, Stroke, TextureHandle, Ui, Vec2};
use openember_library::{PresetInfo, Recents};
use openember_ui::theme;

/// Width of one card.
const CARD_WIDTH: f32 = 200.0;
/// Height of one card: picture, title, size, time and the two buttons.
const CARD_HEIGHT: f32 = 184.0;
/// Height of the picture in a card.
const PICTURE_HEIGHT: f32 = 62.0;

/// What the user asked for in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Open a project file.
    OpenProject(PathBuf),
    /// Open a preset by id.
    OpenPreset(String),
    /// Start a new project.
    NewProject,
    /// Take one file out of the recent list.
    RemoveRecent(PathBuf),
}

/// The window and its state.
#[derive(Default)]
pub struct ProjectManager {
    /// True while the window is shown.
    pub open: bool,
    /// Search text that filters both grids.
    search: String,
    /// The entry waiting for a delete confirmation.
    confirm: Option<PathBuf>,
    /// Title of that entry, for the question.
    confirm_title: String,
    /// One line under the grids.
    note: String,
}

impl ProjectManager {
    /// True while a delete is waiting for an answer.
    pub fn confirming(&self) -> bool {
        self.confirm.is_some()
    }

    /// Draws the window. `thumbs` is keyed by thumbnail key and `keys` maps a
    /// preset id to its key, the same two maps the library keeps.
    pub fn show(
        &mut self,
        ui: &Ui,
        recents: &mut Recents,
        presets: &[PresetInfo],
        thumbs: &HashMap<String, TextureHandle>,
        keys: &HashMap<String, String>,
    ) -> Option<Action> {
        if !self.open {
            return None;
        }
        let mut action = None;
        let mut open = self.open;
        egui::Window::new("Project manager")
            .open(&mut open)
            .collapsible(false)
            // One size, as EmberGen's manager has, so the two grids keep their
            // room and a long list scrolls inside the window.
            .resizable(false)
            .fixed_size(egui::vec2(940.0, 700.0))
            .default_pos(egui::pos2(300.0, 60.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Projects and presets")
                            .size(theme::FONT_LABEL)
                            .color(theme::text())
                            .strong(),
                    );
                    ui.add_space(theme::SPACE_8);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text("search by name")
                            .desired_width(240.0),
                    );
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::primary_button(ui, "＋ New project").clicked() {
                            action = Some(Action::NewProject);
                        }
                    });
                });
                ui.separator();

                if let Some(picked) = self.confirm_row(ui, recents) {
                    action = Some(picked);
                }

                let projects: Vec<(PathBuf, String, String, String, bool)> = recents
                    .items
                    .iter()
                    .filter(|entry| entry.kind == "project")
                    .filter(|entry| matches(&entry.title, &self.search))
                    .map(|entry| {
                        (
                            entry.path.clone(),
                            entry.title.clone(),
                            entry.size_text(),
                            entry.opened_text(),
                            entry.is_missing(),
                        )
                    })
                    .collect();
                ui.label(
                    RichText::new("Recent projects")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted())
                        .strong(),
                );
                if projects.is_empty() {
                    ui.label(
                        RichText::new("No recent projects yet.")
                            .size(theme::FONT_SMALL)
                            .color(theme::faint()),
                    );
                }
                self.grid(ui, &projects, thumbs, keys, presets, &mut action);

                ui.add_space(theme::SPACE_8);
                let presets_list: Vec<(PathBuf, String, String, String, bool)> = recents
                    .items
                    .iter()
                    .filter(|entry| entry.kind == "preset")
                    .filter(|entry| matches(&entry.title, &self.search))
                    .map(|entry| {
                        (
                            entry.path.clone(),
                            entry.title.clone(),
                            entry.size_text(),
                            entry.opened_text(),
                            entry.is_missing(),
                        )
                    })
                    .collect();
                ui.label(
                    RichText::new("Recent presets")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted())
                        .strong(),
                );
                if presets_list.is_empty() {
                    ui.label(
                        RichText::new("No recent presets yet. Open the Library to try one.")
                            .size(theme::FONT_SMALL)
                            .color(theme::faint()),
                    );
                }
                self.grid(ui, &presets_list, thumbs, keys, presets, &mut action);

                if !self.note.is_empty() {
                    ui.add_space(theme::SPACE_8);
                    ui.label(
                        RichText::new(&self.note)
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                }
            });
        self.open = open;
        action
    }

    /// One row of cards, four to a line.
    fn grid(
        &mut self,
        ui: &mut Ui,
        rows: &[(PathBuf, String, String, String, bool)],
        thumbs: &HashMap<String, TextureHandle>,
        keys: &HashMap<String, String>,
        presets: &[PresetInfo],
        action: &mut Option<Action>,
    ) {
        ui.horizontal_wrapped(|ui| {
            for (path, title, size, opened, missing) in rows {
                let id = preset_id_for(title, path, presets);
                let texture = keys
                    .get(&id)
                    .and_then(|key| thumbs.get(key))
                    .or_else(|| thumbs.get(&id));
                let (clicked, delete) =
                    card(ui, title, size, opened, *missing, texture, &mut self.search);
                if clicked {
                    // A preset opens through its id, which the library knows;
                    // any other file opens as a project.
                    *action = Some(if presets.iter().any(|preset| preset.title == *title) {
                        Action::OpenPreset(id)
                    } else {
                        Action::OpenProject(path.clone())
                    });
                }
                if delete {
                    self.confirm = Some(path.clone());
                    self.confirm_title = title.clone();
                }
            }
        });
    }

    /// The question a delete shows first. Returns the action when answered.
    fn confirm_row(&mut self, ui: &mut Ui, recents: &mut Recents) -> Option<Action> {
        let path = self.confirm.clone()?;
        let mut answer = None;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Remove {} from the recent list?",
                    self.confirm_title
                ))
                .size(theme::FONT_SMALL)
                .color(theme::text()),
            );
            if ui.small_button("Remove").clicked() {
                recents.remove(&path);
                self.note = format!("{} removed from the list.", self.confirm_title);
                answer = Some(Action::RemoveRecent(path.clone()));
                self.confirm = None;
            }
            if ui.small_button("Cancel").clicked() {
                self.confirm = None;
            }
        });
        answer
    }
}

/// The id the library uses for a recent entry: the preset with that title, or
/// the file stem.
fn preset_id_for(title: &str, path: &Path, presets: &[PresetInfo]) -> String {
    if let Some(preset) = presets.iter().find(|preset| preset.title == title) {
        return preset.id.clone();
    }
    path.file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// A title matches when the search text is in it, ignoring case.
fn matches(title: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty() || title.to_lowercase().contains(&query)
}

/// Draws one card. Returns `(open it, ask to delete it)`.
fn card(
    ui: &mut Ui,
    title: &str,
    size: &str,
    opened: &str,
    missing: bool,
    texture: Option<&TextureHandle>,
    _search: &mut String,
) -> (bool, bool) {
    let mut open = false;
    let mut delete = false;
    let size_vec = Vec2::new(CARD_WIDTH, CARD_HEIGHT);
    let frame = egui::Frame::new()
        .fill(theme::surface_2())
        .stroke(Stroke::new(1.0, theme::card_edge()))
        .corner_radius(theme::RADIUS_PANEL)
        .inner_margin(egui::Margin::same(theme::SPACE_8 as i8));
    let response = frame
        .show(ui, |ui| {
            ui.set_width(size_vec.x - 12.0);
            ui.set_height(size_vec.y - 12.0);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(size_vec.x - 12.0, PICTURE_HEIGHT),
                    Sense::hover(),
                );
                match texture {
                    Some(texture) => {
                        ui.painter().image(
                            texture.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            theme::text(),
                        );
                        ui.painter().rect_stroke(
                            rect,
                            theme::RADIUS_CONTROL,
                            Stroke::new(1.0, theme::card_edge()),
                            egui::StrokeKind::Inside,
                        );
                    }
                    None => {
                        ui.painter().rect_filled(rect, 3.0, theme::bg());
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            title,
                            egui::FontId::proportional(theme::FONT_SMALL),
                            theme::muted(),
                        );
                    }
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(title)
                        .size(theme::FONT_SMALL)
                        .color(theme::text())
                        .strong(),
                );
                ui.label(
                    RichText::new(format!("{size} · {opened}"))
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
                if missing {
                    ui.label(
                        RichText::new("missing")
                            .size(theme::FONT_SMALL)
                            .color(theme::negative()),
                    );
                    if ui.small_button("Remove").clicked() {
                        delete = true;
                    }
                } else if openember_ui::icons::small_icon_button(
                    ui,
                    "x",
                    12.0,
                    theme::muted(),
                    "remove from the list",
                )
                .clicked()
                {
                    delete = true;
                }
            });
        })
        .response;
    if !missing && response.interact(Sense::click()).clicked() {
        open = true;
    }
    (open, delete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_starts_closed_and_asks_nothing() {
        let panel = ProjectManager::default();
        assert!(!panel.open, "the window starts closed");
        assert!(!panel.confirming(), "no delete is waiting");
        assert!(panel.search.is_empty());
    }

    #[test]
    fn the_search_matches_a_title_ignoring_case() {
        assert!(matches("Fire Tornado", "tornado"));
        assert!(matches("Fire Tornado", "FIRE"));
        assert!(matches("Fire Tornado", "   "));
        assert!(!matches("Fire Tornado", "candle"));
        assert_eq!(
            preset_id_for(
                "Saved preset",
                &PathBuf::from("/tmp/presets/fire/saved_preset.ember"),
                &[]
            ),
            "saved_preset"
        );
        assert_eq!(openember_library::size_text(820), "820 B");
    }
}
