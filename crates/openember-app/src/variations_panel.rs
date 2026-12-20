//! The export variations window: a list of seeded rows and a Run all button.
//!
//! Each row is a [`openember_graph::Variation`]: a name, a seed and the four
//! values the seed picks. A run writes one folder per variation beside the main
//! export, and the rows live in the document, so a saved scene opens with the
//! same list.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use egui::{RichText, Ui};
use openember_graph::Document;
use openember_io::export::{ExportSettings, Progress, export};
use openember_ui::theme;

use crate::export_source::SceneSource;

/// One line of the progress row.
pub fn progress_line(index: usize, total: usize, frame: u32, frames: u32, name: &str) -> String {
    format!(
        "variation {} of {total} · frame {frame} of {frames} · writing {name}",
        index + 1
    )
}

enum Message {
    Progress {
        index: usize,
        total: usize,
        frame: u32,
        frames: u32,
        name: String,
        fraction: f32,
    },
    Done {
        folders: usize,
        failed: Vec<String>,
        seconds: f32,
    },
}

enum State {
    Idle,
    Running {
        receiver: Receiver<Message>,
        cancel: Arc<AtomicBool>,
        line: String,
        fraction: f32,
        started: Instant,
    },
}

/// The window and the state of the last run.
pub struct VariationsPanel {
    /// True while the window is open.
    pub open: bool,
    state: State,
    note: String,
}

impl Default for VariationsPanel {
    fn default() -> Self {
        Self {
            open: false,
            state: State::Idle,
            note: "Each variation writes its own folder beside the main export.".to_string(),
        }
    }
}

impl VariationsPanel {
    /// Draws the window. True when the rows changed, so the scene needs saving.
    pub fn show(&mut self, ui: &Ui, document: &mut Document, base: &ExportSettings) -> bool {
        self.poll();
        if !self.open {
            return false;
        }
        let mut open = self.open;
        let mut changed = false;
        egui::Window::new("Export variations")
            .open(&mut open)
            .collapsible(false)
            .default_pos(egui::pos2(180.0, 60.0))
            .default_width(680.0)
            .show(ui.ctx(), |ui| {
                changed |= self.rows(ui, document);
                ui.separator();
                self.buttons(ui, document, base);
                self.progress_row(ui);
                ui.label(RichText::new(&self.note).small().color(theme::muted()));
            });
        self.open = open;
        changed
    }

    /// The list of variations, one row each.
    fn rows(&mut self, ui: &mut Ui, document: &mut Document) -> bool {
        let mut changed = false;
        let running = matches!(self.state, State::Running { .. });
        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                egui::Grid::new("variation_rows")
                    .num_columns(7)
                    .min_col_width(56.0)
                    .spacing([6.0, 4.0])
                    .show(ui, |ui| {
                        for title in ["Name", "Seed", "Size", "Frames", "Rate", "Colour", ""] {
                            ui.label(
                                RichText::new(title)
                                    .size(theme::FONT_SMALL)
                                    .color(theme::muted()),
                            );
                        }
                        ui.end_row();
                        let mut remove = None;
                        for (index, row) in document.variations.iter_mut().enumerate() {
                            let name = ui.add_enabled_ui(!running, |ui| {
                                ui.add_sized(
                                    [150.0, 20.0],
                                    egui::TextEdit::singleline(&mut row.name),
                                )
                            });
                            let name = name.inner;
                            changed |= name.changed();
                            let seed = ui.add_enabled(
                                !running,
                                egui::DragValue::new(&mut row.seed).speed(1.0),
                            );
                            if seed.changed() {
                                row.reroll();
                                changed = true;
                            }
                            changed |= ui
                                .add_enabled(
                                    !running,
                                    egui::DragValue::new(&mut row.resolution)
                                        .range(32..=512)
                                        .speed(1.0),
                                )
                                .changed();
                            changed |= ui
                                .add_enabled(
                                    !running,
                                    egui::DragValue::new(&mut row.frames)
                                        .range(1..=240)
                                        .speed(1.0),
                                )
                                .changed();
                            changed |= ui
                                .add_enabled(
                                    !running,
                                    egui::DragValue::new(&mut row.rate)
                                        .range(0.1..=4.0)
                                        .speed(0.01),
                                )
                                .changed();
                            changed |= ui
                                .add_enabled(
                                    !running,
                                    egui::DragValue::new(&mut row.colour)
                                        .range(0.0..=1.0)
                                        .speed(0.01),
                                )
                                .changed();
                            if openember_ui::icons::small_icon_button(
                                ui,
                                "trash",
                                12.0,
                                if running {
                                    theme::faint()
                                } else {
                                    theme::muted()
                                },
                                "remove this variation",
                            )
                            .clicked()
                                && !running
                            {
                                remove = Some(index);
                            }
                            ui.end_row();
                        }
                        if let Some(index) = remove {
                            document.remove_variation(index);
                            changed = true;
                        }
                    });
            });
        let count = document.variations.len();
        ui.label(
            RichText::new(format!(
                "{count} variation{}",
                if count == 1 { "" } else { "s" }
            ))
            .small()
            .color(theme::muted()),
        );
        if ui
            .add_enabled(!running, egui::Button::new("＋ Add variation").small())
            .on_hover_text("one more row, seeded from the last one")
            .clicked()
        {
            let seed = document
                .variations
                .last()
                .map(|row| row.seed.wrapping_add(1))
                .unwrap_or(1);
            document.add_variation(seed);
            changed = true;
        }
        changed
    }

    /// Run all, Cancel and the count of the run.
    fn buttons(&mut self, ui: &mut Ui, document: &Document, base: &ExportSettings) {
        let running = matches!(self.state, State::Running { .. });
        ui.horizontal(|ui| {
            let run = ui
                .add_enabled(
                    !running && !document.variations.is_empty(),
                    egui::Button::new("Run all"),
                )
                .on_hover_text("one folder per variation, beside the main export");
            if run.clicked() {
                self.start(document, base);
            }
            if ui
                .add_enabled(running, egui::Button::new("Cancel"))
                .clicked()
                && let State::Running { cancel, .. } = &self.state
            {
                cancel.store(true, Ordering::Relaxed);
            }
            ui.label(
                RichText::new(format!(
                    "{:?} · {} frame(s) each at the longest run",
                    base.format.label(),
                    document
                        .variations
                        .iter()
                        .map(|row| row.frames)
                        .max()
                        .unwrap_or(0)
                ))
                .small()
                .color(theme::muted()),
            );
        });
    }

    /// Starts every variation on one thread, in list order.
    fn start(&mut self, document: &Document, base: &ExportSettings) {
        let variations = document.variations.clone();
        if variations.is_empty() {
            self.note = "Add a variation first.".to_string();
            return;
        }
        let document = document.clone();
        let base = base.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let started = Instant::now();
            let total = variations.len();
            let mut folders = 0usize;
            let mut failed = Vec::new();
            for (index, variation) in variations.iter().enumerate() {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let folder = variation.folder_name();
                let mut settings = base.clone();
                settings.start = 0;
                settings.end = variation.frames.saturating_sub(1);
                settings.name = folder.clone();
                let patched = variation.apply(&document);
                let outcome = SceneSource::new(&patched, &settings).and_then(|mut source| {
                    let report = sender.clone();
                    export(&settings, &mut source, &flag, &mut |progress: Progress| {
                        let fraction = (index as f32 + progress.fraction()) / total.max(1) as f32;
                        let _ = report.send(Message::Progress {
                            index,
                            total,
                            frame: progress.current,
                            frames: variation.frames,
                            name: folder.clone(),
                            fraction,
                        });
                    })
                    .map_err(|error| error.to_string())
                });
                match outcome {
                    Ok(_) => folders += 1,
                    Err(error) => failed.push(format!("{folder}: {error}")),
                }
            }
            let _ = sender.send(Message::Done {
                folders,
                failed,
                seconds: started.elapsed().as_secs_f32(),
            });
        });
        self.note = "Running every variation…".to_string();
        self.state = State::Running {
            receiver,
            cancel,
            line: "starting".to_string(),
            fraction: 0.0,
            started: Instant::now(),
        };
    }

    fn poll(&mut self) {
        let State::Running {
            receiver,
            line,
            fraction,
            started,
            ..
        } = &mut self.state
        else {
            return;
        };
        let mut done = None;
        loop {
            match receiver.try_recv() {
                Ok(Message::Progress {
                    index,
                    total,
                    frame,
                    frames,
                    name,
                    fraction: at,
                }) => {
                    *line = progress_line(index, total, frame, frames, &name);
                    *fraction = at.clamp(0.0, 1.0);
                }
                Ok(Message::Done {
                    folders,
                    failed,
                    seconds,
                }) => {
                    done = Some((folders, failed, seconds));
                    break;
                }
                Err(_) => break,
            }
        }
        let elapsed = started.elapsed().as_secs_f32();
        if let Some((folders, failed, seconds)) = done {
            self.note = if failed.is_empty() {
                format!("Wrote {folders} folder(s) in {seconds:.1}s")
            } else {
                format!(
                    "Wrote {folders} folder(s) in {seconds:.1}s, {} failed: {}",
                    failed.len(),
                    failed.join("; ")
                )
            };
            self.state = State::Idle;
        } else {
            self.note = format!("Running… {elapsed:.0}s");
        }
    }

    fn progress_row(&mut self, ui: &mut Ui) {
        let State::Running {
            line,
            fraction,
            started,
            ..
        } = &self.state
        else {
            return;
        };
        ui.add(egui::ProgressBar::new(*fraction).text(format!("{:.0}%", fraction * 100.0)));
        ui.label(
            RichText::new(format!(
                "{line} · {:.0}s elapsed",
                started.elapsed().as_secs_f32()
            ))
            .small()
            .color(theme::muted()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_progress_line_names_the_variation_and_the_frame() {
        assert_eq!(
            progress_line(1, 4, 3, 10, "seed-7"),
            "variation 2 of 4 · frame 3 of 10 · writing seed-7"
        );
    }

    #[test]
    fn the_window_starts_closed() {
        let panel = VariationsPanel::default();
        assert!(!panel.open);
        assert!(matches!(panel.state, State::Idle));
    }
}
