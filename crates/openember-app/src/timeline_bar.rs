//! The timeline bar: transport, scrub track and the keys that drive them.

use egui::{Align2, FontId, Key, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::Timeline;
use openember_ui::theme;

/// State the bar keeps between frames.
#[derive(Default)]
pub struct TimelineUi {
    /// True while the curve editor window is open.
    pub curve_open: bool,
    /// Frame a scrub is solving towards, shown on the bar.
    pub scrubbing: Option<u32>,
    /// Seconds the last seek took, when it was slow.
    pub last_seek: Option<f32>,
    /// True when the timeline shows seconds instead of frames, which Shift+F
    /// switches.
    pub show_seconds: bool,
}

/// One thing the user asked the timeline to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Start playing.
    Play,
    /// Stop playing.
    Pause,
    /// Move by whole frames.
    Step(i32),
    /// Jump to the first frame.
    Start,
    /// Jump to the last frame.
    End,
    /// Move to one frame.
    Seek(u32),
    /// Turn looping on or off.
    Loop(bool),
    /// Open or close the curve editor.
    Curve,
}

/// What the scrub track marks besides the playhead.
pub struct Rail<'a> {
    /// Keyed paths of the selected node, or empty for every key in the scene.
    pub selected: &'a [&'static str],
    /// MIDI notes as (start frame, end frame, channel).
    pub notes: &'a [(u32, u32, u8)],
}

/// Draws the bar and returns what the user asked for.
pub fn bar(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u64,
    playing: bool,
    state: &mut TimelineUi,
    rail: Rail<'_>,
    keys: &crate::shortcuts::KeyMap,
) -> Vec<Action> {
    let selected = rail.selected;
    let notes = rail.notes;
    use crate::shortcuts::{Command, tip};
    let mut actions = Vec::new();
    egui::Panel::bottom("openember_timeline")
        .exact_size(theme::TIMELINE_BAR_HEIGHT)
        .resizable(false)
        .show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .button("|<")
                    .on_hover_text(tip(keys, Command::Reset, "jump to start"))
                    .clicked()
                {
                    actions.push(Action::Start);
                }
                if ui.button("<").on_hover_text("step back").clicked() {
                    actions.push(Action::Step(-1));
                }
                let label = if playing { "Pause" } else { "Play" };
                if ui
                    .button(label)
                    .on_hover_text(tip(keys, Command::PlayPause, "play or pause"))
                    .clicked()
                {
                    actions.push(if playing { Action::Pause } else { Action::Play });
                }
                if ui
                    .button(">")
                    .on_hover_text(tip(keys, Command::NextFrame, "next frame"))
                    .clicked()
                {
                    actions.push(Action::Step(1));
                }
                if ui.button(">|").on_hover_text("jump to end").clicked() {
                    actions.push(Action::End);
                }
                let loop_label = if timeline.looping {
                    "Loop on"
                } else {
                    "Loop off"
                };
                if ui
                    .selectable_label(timeline.looping, loop_label)
                    .on_hover_text(tip(keys, Command::Loop, "loop the timeline"))
                    .clicked()
                {
                    actions.push(Action::Loop(!timeline.looping));
                }
                let clock = if state.show_seconds {
                    let fps = timeline.fps.max(1) as f32;
                    format!(
                        "{:.2} / {:.2} s",
                        frame as f32 / fps,
                        timeline.end as f32 / fps
                    )
                } else {
                    format!("{} / {}", frame, timeline.frame_count())
                };
                ui.label(
                    RichText::new(clock)
                        .size(theme::FONT_SMALL)
                        .color(theme::text()),
                )
                .on_hover_text(tip(
                    keys,
                    Command::FramesSeconds,
                    "frames or seconds",
                ));
                ui.label(
                    RichText::new(format!("{} fps", timeline.fps))
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
                if ui.button("Curves").clicked() {
                    actions.push(Action::Curve);
                }
                if let Some(target) = state.scrubbing {
                    ui.label(
                        RichText::new(format!("solving to frame {target}"))
                            .size(theme::FONT_SMALL)
                            .color(theme::accent()),
                    );
                } else if let Some(seconds) = state.last_seek {
                    ui.label(
                        RichText::new(format!("last scrub {seconds:.1}s"))
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                }
            });
            ui.add_space(theme::SPACE_4);
            if let Some(target) = track(ui, timeline, frame, selected, notes) {
                actions.push(Action::Seek(target));
            }
        });
    stepper_keys(ui, &mut actions);
    actions
}

/// The scrub track: a rail with a playhead and a dot per key. Returns the
/// frame under the pointer while it is dragged.
fn track(
    ui: &mut Ui,
    timeline: &Timeline,
    frame: u64,
    selected: &[&'static str],
    notes: &[(u32, u32, u8)],
) -> Option<u32> {
    let width = ui.available_width().max(80.0);
    let height = theme::TRACK_HEIGHT + theme::SPACE_16;
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, height), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let rail = Rect::from_min_max(
        pos2(
            rect.min.x + theme::SPACE_4,
            rect.max.y - theme::SPACE_4 - theme::TRACK_HEIGHT,
        ),
        pos2(rect.max.x - theme::SPACE_4, rect.max.y - theme::SPACE_4),
    );
    let radius = theme::RADIUS_CONTROL as f32;
    let span = timeline.end.saturating_sub(timeline.start).max(1) as f32;
    let x_of = |value: f32| rail.min.x + (value - timeline.start as f32) / span * rail.width();
    let head = x_of(frame as f32);
    // The rail is light enough to see against the bar (4.5:1), and the part
    // already played is lighter still.
    painter.rect_filled(rail, radius, theme::track());
    let done = Rect::from_min_max(rail.min, pos2(head, rail.max.y));
    painter.rect_filled(done, radius, theme::track_fill());
    painter.rect_stroke(
        rail,
        radius,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    // One dot per key of the selected node; with nothing selected, one dot per
    // key in the scene, so the rail always says where the keys are.
    // MIDI notes as blocks above the rail, so it is clear what lands where.
    let block_top = rail.min.y - theme::SPACE_4 - 2.0;
    for (start, end, channel) in notes {
        let left = x_of(*start as f32);
        let right = x_of(*end as f32).max(left + 2.0);
        let block = Rect::from_min_max(
            pos2(left, block_top - 3.0),
            pos2(right.min(rail.max.x), block_top),
        );
        painter.rect_filled(block, 1.0, theme::notice());
        if *channel == 9 {
            painter.rect_stroke(
                block,
                1.0,
                Stroke::new(1.0, theme::accent_deep()),
                egui::StrokeKind::Inside,
            );
        }
    }
    for key in &timeline.keys {
        if !selected.is_empty() && !selected.contains(&key.path.as_str()) {
            continue;
        }
        let x = x_of(key.frame as f32);
        painter.circle_filled(
            pos2(x, rail.center().y),
            theme::SPACE_4,
            theme::accent_deep(),
        );
    }
    painter.line_segment(
        [
            pos2(head, rail.min.y - theme::SPACE_4),
            pos2(head, rail.max.y + theme::SPACE_4),
        ],
        Stroke::new(theme::PLAYHEAD_WIDTH * 1.5, theme::playhead()),
    );
    let label = |text: String, at: Pos2, align: Align2| {
        painter.text(
            at,
            align,
            text,
            FontId::proportional(theme::FONT_SMALL),
            theme::muted(),
        );
    };
    label(
        timeline.start.to_string(),
        pos2(rail.min.x, rect.min.y),
        Align2::LEFT_TOP,
    );
    label(
        timeline.end.to_string(),
        pos2(rail.max.x, rect.min.y),
        Align2::RIGHT_TOP,
    );
    if response.dragged() || response.clicked() {
        let x = response.interact_pointer_pos()?.x;
        let t = ((x - rail.min.x) / rail.width()).clamp(0.0, 1.0);
        return Some(timeline.clamp(timeline.start as f32 + t * span));
    }
    None
}

/// Home and End jump. Every other key is in the app's one key map.
fn stepper_keys(ui: &Ui, actions: &mut Vec<Action>) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    ui.input(|input| {
        if input.key_pressed(Key::Home) {
            actions.push(Action::Start);
        }
        if input.key_pressed(Key::End) {
            actions.push(Action::End);
        }
    });
}
