//! The "Save as preset" dialog.

use egui::RichText;
use openember_ui::theme;

/// What the dialog collected.
pub struct SavedPreset {
    /// Display name.
    pub title: String,
    /// One line that says what the effect is.
    pub description: String,
    /// Tags, split on commas.
    pub tags: Vec<String>,
    /// Sub-folder of the presets folder. Empty means the root.
    pub folder: String,
}

/// The dialog's fields.
#[derive(Default)]
pub struct SaveDialog {
    /// True while the window is shown.
    pub open: bool,
    /// Name field.
    pub title: String,
    /// Description field.
    pub description: String,
    /// Comma separated tags.
    pub tags: String,
    /// Sub-folder of the presets folder, for example `fire`.
    pub folder: String,
}

impl SaveDialog {
    /// Opens the dialog with the document name filled in.
    pub fn open_for(&mut self, name: &str) {
        self.open = true;
        if self.title.trim().is_empty() {
            self.title = name.to_string();
        }
    }

    /// Shows the window. Returns the values when the user saves.
    pub fn show(&mut self, context: &egui::Context) -> Option<SavedPreset> {
        if !self.open {
            return None;
        }
        let mut saved = None;
        let mut open = self.open;
        egui::Window::new("Save as preset")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(context, |ui| {
                ui.label(RichText::new("Name").size(theme::FONT_SMALL));
                ui.add(egui::TextEdit::singleline(&mut self.title).desired_width(280.0));
                ui.label(RichText::new("Description").size(theme::FONT_SMALL));
                ui.add(egui::TextEdit::singleline(&mut self.description).desired_width(280.0));
                ui.label(RichText::new("Tags, comma separated").size(theme::FONT_SMALL));
                ui.add(egui::TextEdit::singleline(&mut self.tags).desired_width(280.0));
                ui.label(RichText::new("Folder in the presets folder").size(theme::FONT_SMALL));
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(280.0));
                ui.horizontal(|ui| {
                    let ready = !self.title.trim().is_empty();
                    if ui.add_enabled(ready, egui::Button::new("Save")).clicked() {
                        saved = Some(SavedPreset {
                            title: self.title.trim().to_string(),
                            description: self.description.trim().to_string(),
                            tags: self
                                .tags
                                .split(',')
                                .map(|tag| tag.trim().to_lowercase())
                                .filter(|tag| !tag.is_empty())
                                .collect(),
                            folder: self.folder.trim().to_string(),
                        });
                    }
                    if ui.button("Cancel").clicked() {
                        self.open = false;
                    }
                });
            });
        if saved.is_some() {
            self.open = false;
        } else {
            self.open = open;
        }
        saved
    }
}
