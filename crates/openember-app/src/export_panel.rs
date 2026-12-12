//! The export inspector: settings, a progress row and a cancel button.
//!
//! The run itself happens on a thread, so the window stays alive while frames
//! are solved and written. It uses the same simulation and renderer as the
//! viewport, through [`crate::export_source::SceneSource`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use egui::{RichText, Ui};
use openember_graph::Document;
use openember_io::export::{ExportSettings, Format, Outcome, Progress, export};

use crate::export_source::SceneSource;

enum Message {
    Progress(Progress),
    Done(Box<Outcome>),
    Failed(String),
}

enum State {
    Idle,
    Running {
        receiver: Receiver<Message>,
        cancel: Arc<AtomicBool>,
        progress: Progress,
        started: Instant,
    },
}

/// The window, its settings and the state of the last run.
pub struct ExportPanel {
    /// True while the window is open.
    pub open: bool,
    settings: ExportSettings,
    state: State,
    note: String,
    outcome: Option<Outcome>,
}

impl ExportPanel {
    /// Opens the window with the range of the timeline and the scene's choice
    /// of one file with all passes or beauty only.
    pub fn open_at(&mut self, timeline: &openember_graph::Timeline, document: &Document) {
        self.open = true;
        self.settings.start = timeline.start;
        self.settings.end = timeline.end;
        self.settings.format = if document.graph.export_all_passes() {
            Format::ExrLayers
        } else {
            Format::Exr
        };
    }
}

impl Default for ExportPanel {
    fn default() -> Self {
        let settings = ExportSettings {
            name: "plume".to_string(),
            folder: "assets/exports".into(),
            width: 512,
            height: 288,
            ..Default::default()
        };
        Self {
            open: false,
            settings,
            state: State::Idle,
            note: "The exporter runs the solver from frame 0 when the scene is not simulated yet."
                .into(),
            outcome: None,
        }
    }
}

impl ExportPanel {
    /// Draws the window. `document` is what a new run exports. True when the
    /// panel changed the scene, so the graph is saved with the new choice.
    pub fn show(&mut self, ui: &Ui, document: &mut Document) -> bool {
        self.poll();
        if !self.open {
            return false;
        }
        let mut open = self.open;
        let mut changed = false;
        egui::Window::new("Export")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(340.0)
            .show(ui.ctx(), |ui| {
                let before = self.settings.format;
                crate::export_fields::draw(ui, &mut self.settings);
                // One setting behind both: a change in the format combo writes
                // the scene, and the row below is the saved value.
                if self.settings.format != before
                    && matches!(self.settings.format, Format::Exr | Format::ExrLayers)
                {
                    document
                        .graph
                        .set_export_all_passes(self.settings.format == Format::ExrLayers);
                    changed = true;
                }
                self.sync_format(document);
                changed |= self.layers_row(ui, document);
                ui.separator();
                ui.label(RichText::new(&self.note).small());
                ui.label(
                    RichText::new(format!(
                        "{} frame(s), {}x{}, {}",
                        self.settings.frames(),
                        self.settings.width,
                        self.settings.height,
                        self.settings.pass
                    ))
                    .small(),
                );
                ui.separator();
                self.buttons(ui, document);
                self.progress_row(ui);
            });
        self.open = open;
        changed
    }

    /// Keeps the format combo on the scene's saved choice, so the combo and the
    /// EXR passes row can never disagree.
    fn sync_format(&mut self, document: &Document) {
        let all = document.graph.export_all_passes();
        match self.settings.format {
            Format::ExrLayers if !all => self.settings.format = Format::Exr,
            Format::Exr if all => self.settings.format = Format::ExrLayers,
            _ => {}
        }
    }

    /// The EXR choice: one file with every pass, or the beauty pass alone.
    ///
    /// The choice lives in the scene, so a saved document opens with the same
    /// answer, and it sets the export format to match.
    fn layers_row(&mut self, ui: &mut Ui, document: &mut Document) -> bool {
        let all = document.graph.export_all_passes();
        let mut changed = false;
        ui.label(RichText::new("EXR passes").strong());
        ui.horizontal(|ui| {
            if ui
                .selectable_label(all, "One file, all passes")
                .on_hover_text("every pass as its own layer in one EXR")
                .clicked()
                && !all
            {
                document.graph.set_export_all_passes(true);
                self.settings.format = Format::ExrLayers;
                changed = true;
            }
            if ui
                .selectable_label(!all, "Beauty only")
                .on_hover_text("one layer, the graded look")
                .clicked()
                && all
            {
                document.graph.set_export_all_passes(false);
                if self.settings.format == Format::ExrLayers {
                    self.settings.format = Format::Exr;
                }
                changed = true;
            }
        });
        let layers = document.graph.export_layers().join(", ");
        ui.label(RichText::new(format!("layers: {layers}")).small());
        if all {
            ui.label(
                RichText::new("All passes renders five passes a frame, about five times slower.")
                    .small(),
            );
        }
        changed
    }

    fn buttons(&mut self, ui: &mut Ui, document: &Document) {
        let running = matches!(self.state, State::Running { .. });
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!running, egui::Button::new("Start"))
                .clicked()
            {
                self.start(document);
            }
            let cancelled = ui
                .add_enabled(running, egui::Button::new("Cancel"))
                .clicked();
            if cancelled && let State::Running { cancel, .. } = &self.state {
                cancel.store(true, Ordering::Relaxed);
            }
            if let Some(outcome) = &self.outcome {
                ui.label(
                    RichText::new(format!(
                        "{} file(s){}",
                        outcome.files.len(),
                        if outcome.cancelled { ", cancelled" } else { "" }
                    ))
                    .small(),
                );
            }
        });
    }

    fn start(&mut self, document: &Document) {
        if let Err(error) = self.settings.validate() {
            self.note = error.to_string();
            return;
        }
        self.outcome = None;
        self.note =
            "Exporting: the solver runs from frame 0 unless the scene is already simulated."
                .to_string();
        let settings = self.settings.clone();
        let document = document.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let mut source = match SceneSource::new(&document, &settings) {
                Ok(source) => source,
                Err(error) => {
                    let _ = sender.send(Message::Failed(error));
                    return;
                }
            };
            let report = sender.clone();
            let result = export(&settings, &mut source, &flag, &mut |progress| {
                let _ = report.send(Message::Progress(progress));
            });
            let message = match result {
                Ok(outcome) => Message::Done(Box::new(outcome)),
                Err(error) => Message::Failed(error.to_string()),
            };
            let _ = sender.send(message);
        });
        self.state = State::Running {
            receiver,
            cancel,
            progress: Progress::default(),
            started: Instant::now(),
        };
    }

    fn poll(&mut self) {
        let State::Running {
            receiver, progress, ..
        } = &mut self.state
        else {
            return;
        };
        let mut done = None;
        loop {
            match receiver.try_recv() {
                Ok(Message::Progress(next)) => *progress = next,
                Ok(Message::Done(outcome)) => {
                    done = Some(Ok(*outcome));
                    break;
                }
                Ok(Message::Failed(error)) => {
                    done = Some(Err(error));
                    break;
                }
                Err(_) => break,
            }
        }
        if let Some(result) = done {
            match result {
                Ok(outcome) => {
                    self.note = format!(
                        "Wrote {} file(s) to {}",
                        outcome.files.len(),
                        outcome.folder.display()
                    );
                    self.outcome = Some(outcome);
                }
                Err(error) => self.note = format!("Export failed: {error}"),
            }
            self.state = State::Idle;
        }
    }

    fn progress_row(&mut self, ui: &mut Ui) {
        let State::Running {
            progress, started, ..
        } = &self.state
        else {
            return;
        };
        let elapsed = started.elapsed().as_secs_f32();
        let left = progress
            .remaining
            .map(|left| format!("{:.1}s left", left.as_secs_f32()))
            .unwrap_or_else(|| "estimating".to_string());
        ui.add(
            egui::ProgressBar::new(progress.fraction())
                .text(format!("frame {} of {}", progress.done, progress.total)),
        );
        ui.label(
            RichText::new(format!(
                "Frame {} · {:.1}s elapsed · {left}",
                progress.current, elapsed
            ))
            .small(),
        );
    }
}
