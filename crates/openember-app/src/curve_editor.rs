//! The curve editor: one row per keyed parameter, keys as diamonds.

use egui::{Align2, FontId, RichText, Sense, Stroke, Ui, Window, pos2};
use openember_graph::{Interpolation, Timeline};
use openember_ui::theme;

/// Row height in points.
const ROW: f32 = 18.0;

/// Draws the window: the key list of the picked node on the left, the curves
/// on the right.
pub fn window(ui: &Ui, open: &mut bool, timeline: &mut Timeline, frame: u32) {
    Window::new("Curves")
        .open(open)
        .default_width(860.0)
        .default_pos(egui::pos2(300.0, 120.0))
        .show(ui.ctx(), |ui| {
            ui.horizontal_top(|ui| {
                let height = HEIGHT;
                ui.allocate_ui_with_layout(
                    egui::vec2(crate::key_list::WIDTH, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| crate::key_list::panel(ui, timeline, frame),
                );
                ui.separator();
                let width = ui.available_width().max(220.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| curves(ui, timeline, frame),
                );
            });
        });
}

/// Height of the two panes of the window, in points.
const HEIGHT: f32 = 360.0;

/// The curve rows of every keyed parameter.
fn curves(ui: &mut Ui, timeline: &mut Timeline, frame: u32) {
    let paths = timeline.keyed_paths();
    {
        {
            if paths.is_empty() {
                ui.label(
                    RichText::new("No keys yet. Use the diamond next to a parameter.")
                        .size(12.0)
                        .color(theme::muted()),
                );
                return;
            }
            ui.label(
                RichText::new(
                    "drag a key to move it · click a key to change linear, smooth or step · right-click to delete",
                )
                .size(11.0)
                .color(theme::muted()),
            );
            for path in paths {
                row(ui, timeline, &path, frame);
            }
        }
    }
}

fn row(ui: &mut Ui, timeline: &mut Timeline, path: &str, frame: u32) {
    let keys = timeline.keys_of(path);
    let (low, high) = keys.iter().fold((f32::MAX, f32::MIN), |(low, high), key| {
        (low.min(key.value), high.max(key.value))
    });
    let span = (high - low).max(1.0e-3);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(path)
                .size(12.0)
                .color(theme::text())
                .monospace(),
        );
        ui.label(
            RichText::new(format!("{low:.2} .. {high:.2}"))
                .size(11.0)
                .color(theme::muted()),
        );
    });
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, ROW), Sense::hover());
    let painter = ui.painter_at(rect);
    let track = egui::Rect::from_min_max(
        pos2(rect.min.x + 4.0, rect.center().y),
        pos2(rect.max.x - 4.0, rect.center().y),
    );
    painter.line_segment([track.min, track.max], Stroke::new(1.0, theme::line()));
    let start = timeline.start;
    let span_frames = timeline.end.saturating_sub(start).max(1) as f32;
    let x_of = |value: f32| track.min.x + (value - start as f32) / span_frames * track.width();
    let y_of = |value: f32| rect.max.y - 3.0 - (value - low) / span * (ROW - 6.0);
    let head = x_of(frame as f32);
    painter.line_segment(
        [pos2(head, rect.min.y), pos2(head, rect.max.y)],
        Stroke::new(1.0, theme::accent().gamma_multiply(0.6)),
    );
    // The curve itself: one sample every few points, so a linear, a smooth and
    // a step reach read as the shape they make.
    let mut line: Vec<egui::Pos2> = Vec::new();
    let steps = (track.width() / 2.0).clamp(8.0, 512.0) as usize;
    for index in 0..=steps {
        let t = index as f32 / steps as f32;
        let at = start as f32 + t * span_frames;
        if let Some(value) = timeline.value(path, at) {
            line.push(pos2(track.min.x + t * track.width(), y_of(value)));
        }
    }
    if line.len() > 1 {
        painter.add(egui::Shape::line(
            line,
            Stroke::new(1.5, theme::accent().gamma_multiply(0.8)),
        ));
    }
    for key in keys {
        let at = pos2(x_of(key.frame as f32), y_of(key.value));
        let diamond = egui::Shape::convex_polygon(
            vec![
                pos2(at.x, at.y - 4.0),
                pos2(at.x + 4.0, at.y),
                pos2(at.x, at.y + 4.0),
                pos2(at.x - 4.0, at.y),
            ],
            theme::accent(),
            Stroke::new(1.0, theme::bg()),
        );
        painter.add(diamond);
        painter.text(
            pos2(at.x + 6.0, at.y - 6.0),
            Align2::LEFT_BOTTOM,
            key.interpolation.label(),
            FontId::proportional(10.0),
            theme::muted(),
        );
        let hit = egui::Rect::from_center_size(at, egui::vec2(14.0, 14.0));
        let response = ui.interact(
            hit,
            ui.scope_id().with((path, key.frame)),
            Sense::click_and_drag(),
        );
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let t = ((pointer.x - track.min.x) / track.width()).clamp(0.0, 1.0);
            let new_frame = timeline.clamp(start as f32 + t * span_frames);
            let value = low + ((rect.max.y - 3.0 - pointer.y) / (ROW - 6.0)).clamp(0.0, 1.0) * span;
            if new_frame != key.frame {
                timeline.move_key(path, key.frame, new_frame, value);
            } else if let Some(existing) = timeline
                .keys
                .iter_mut()
                .find(|other| other.path == path && other.frame == key.frame)
            {
                existing.value = value;
            }
        } else if response.clicked() {
            let next = match key.interpolation {
                Interpolation::Linear => Interpolation::Smooth,
                Interpolation::Smooth => Interpolation::Step,
                Interpolation::Step => Interpolation::Linear,
            };
            timeline.set_interpolation(path, key.frame, next);
        } else if response.secondary_clicked() {
            timeline.remove_key(path, key.frame);
        }
    }
}
