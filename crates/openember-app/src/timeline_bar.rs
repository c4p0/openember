//! The timeline editor: transport, a tree of animated parameters and a ruler
//! with the blue playhead.
//!
//! The bar keeps the transport and the scrub track. Everything else that the
//! timeline can do lives in the app's one key map, so this file reads no keys
//! except Home and End.

use std::collections::BTreeSet;

use egui::{Align2, FontId, Key, Rect, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::Timeline;
use openember_ui::theme;

/// Width of the parameter tree on the left of the editor.
const TREE_WIDTH: f32 = 230.0;
/// Height of the numbers ruler along the bottom.
const RULER_HEIGHT: f32 = 18.0;

/// State the editor keeps between frames.
#[derive(Default)]
pub struct TimelineUi {
    /// True while the curve editor window is open.
    pub curve_open: bool,
    /// Frame a scrub is solving towards, shown on the bar.
    pub scrubbing: Option<u32>,
    /// Seconds the last seek took, when it was slow.
    pub last_seek: Option<f32>,
    /// True when the clock shows seconds instead of frames, which Shift+F
    /// switches.
    pub show_seconds: bool,
    /// Groups of the parameter tree the user closed.
    pub collapsed: BTreeSet<String>,
    /// The parameter row the user picked.
    pub selected: Option<String>,
    /// Points per frame of the scrub track, which the key list follows.
    pub pixels_per_frame: f32,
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
    /// Fill the window with the editor.
    Maximize,
}

/// What the scrub track marks besides the playhead.
pub struct Rail<'a> {
    /// Keyed paths of the selected node, or empty for every key in the scene.
    pub selected: &'a [&'static str],
    /// MIDI notes as (start frame, end frame, channel).
    pub notes: &'a [(u32, u32, u8)],
}

/// Draws the editor inside `rect` and returns what the user asked for.
#[allow(clippy::too_many_arguments)]
pub fn editor(
    ui: &mut Ui,
    rect: Rect,
    timeline: &mut Timeline,
    frame: u64,
    playing: bool,
    state: &mut TimelineUi,
    groups: &[(String, Vec<&'static str>)],
    rail: Rail<'_>,
    keys: &crate::shortcuts::KeyMap,
) -> Vec<Action> {
    use crate::shortcuts::{Command, tip};
    let mut actions = Vec::new();
    if rect.width() < 4.0 || rect.height() < 4.0 {
        return actions;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);

    // The transport row.
    child.horizontal(|ui| {
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.x = 2.0;
        if crate::panels::handle_icon(ui) {
            actions.push(Action::Maximize);
        }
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
        ui.add_space(6.0);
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
        ui.add_space(8.0);
        ui.label(
            RichText::new(clock)
                .size(theme::FONT_SMALL)
                .color(theme::text()),
        )
        .on_hover_text(tip(keys, Command::FramesSeconds, "frames or seconds"));
        ui.label(
            RichText::new(format!("{} fps", timeline.fps))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(6.0);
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
    });
    child.add_space(4.0);

    // The body: the parameter tree on the left, the track on the right.
    let body = child.available_rect_before_wrap();
    if body.width() < 40.0 || body.height() < 20.0 {
        return actions;
    }
    let tree_width = TREE_WIDTH.min(body.width() * 0.45);
    let tree_rect = Rect::from_min_max(body.min, pos2(body.min.x + tree_width, body.max.y));
    let track_rect = Rect::from_min_max(pos2(tree_rect.max.x, body.min.y), body.max);

    // The key list beside the curve editor reads the same scale, so a frame
    // sits at the same place in both.
    let frames = timeline.end.saturating_sub(timeline.start) + 1;
    state.pixels_per_frame = track_rect.width() / frames.max(1) as f32;
    crate::key_list::publish(child.ctx(), rail.selected, state.pixels_per_frame);
    for request in crate::key_list::take(child.ctx()) {
        match request {
            crate::key_list::Request::Seek(target) => actions.push(Action::Seek(target)),
            crate::key_list::Request::Remove { path, frame } => {
                crate::key_list::remove(timeline, &path, frame);
            }
        }
    }

    child.painter().vline(
        tree_rect.max.x,
        body.y_range(),
        Stroke::new(1.0, theme::line()),
    );
    tree(&mut child, tree_rect, timeline, state, groups);

    if let Some(target) = track(
        &mut child,
        track_rect,
        timeline,
        frame,
        state.show_seconds,
        rail.selected,
        rail.notes,
    ) {
        actions.push(Action::Seek(target));
    }

    ui.advance_cursor_after_rect(rect);
    stepper_keys(ui, &mut actions);
    actions
}

/// The collapsible parameter tree: one group per node, one row per path.
fn tree(
    ui: &mut Ui,
    rect: Rect,
    timeline: &Timeline,
    state: &mut TimelineUi,
    groups: &[(String, Vec<&'static str>)],
) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(egui::vec2(0.0, 2.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    egui::ScrollArea::vertical()
        .id_salt("openember_timeline_tree")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            if groups.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("no animated parameters yet")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
                return;
            }
            for (name, paths) in groups {
                let open = !state.collapsed.contains(name);
                let arrow = if open { "v" } else { ">" };
                let response = ui.add(
                    egui::Button::new(
                        RichText::new(format!(" {arrow} {}", capitalise(name)))
                            .size(theme::FONT_SMALL)
                            .color(theme::text()),
                    )
                    .frame(false),
                );
                if response.clicked() {
                    if open {
                        state.collapsed.insert(name.clone());
                    } else {
                        state.collapsed.remove(name);
                    }
                }
                if !open {
                    continue;
                }
                for path in paths {
                    let last = path.rsplit('.').next().unwrap_or(path);
                    let count = timeline.keys_of(path).len();
                    let picked = state.selected.as_deref() == Some(*path);
                    let label = format!("      {}  ({count})", capitalise(last));
                    let colour = if picked {
                        theme::accent()
                    } else {
                        theme::muted()
                    };
                    let row = ui.add(
                        egui::Button::new(
                            RichText::new(label).size(theme::FONT_SMALL).color(colour),
                        )
                        .frame(false),
                    );
                    if row.clicked() {
                        state.selected = Some((*path).to_string());
                    }
                }
            }
            ui.add_space(4.0);
        });
}

/// The track: keys, the numbers ruler and the blue playhead. Returns the frame
/// under the pointer while it is dragged.
#[allow(clippy::too_many_arguments)]
fn track(
    ui: &mut Ui,
    rect: Rect,
    timeline: &Timeline,
    frame: u64,
    show_seconds: bool,
    only: &[&'static str],
    notes: &[(u32, u32, u8)],
) -> Option<u32> {
    let response = ui.interact(
        rect,
        ui.scope_id().with("openember_timeline_track"),
        Sense::click_and_drag(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::surface_2());
    let ruler = Rect::from_min_max(pos2(rect.min.x, rect.max.y - RULER_HEIGHT), rect.max);
    let lane = Rect::from_min_max(rect.min, pos2(rect.max.x, ruler.min.y));
    painter.rect_filled(ruler, 0.0, theme::surface_3());
    painter.hline(
        ruler.x_range(),
        ruler.min.y,
        Stroke::new(1.0, theme::line()),
    );

    let span = timeline.end.saturating_sub(timeline.start).max(1) as f32;
    let x_of =
        |value: f32| rect.min.x + (value - timeline.start as f32) / span * rect.width().max(1.0);
    let head = x_of(frame as f32);

    // One dot per key: the selected node's keys, or every key in the scene.
    for key in &timeline.keys {
        if !only.is_empty() && !only.contains(&key.path.as_str()) {
            continue;
        }
        let x = x_of(key.frame as f32);
        painter.circle_filled(
            pos2(x, lane.min.y + 10.0),
            theme::SPACE_4,
            theme::accent_deep(),
        );
    }
    for (start, end, channel) in notes {
        let left = x_of(*start as f32);
        let right = x_of(*end as f32).max(left + 2.0);
        let block = Rect::from_min_max(
            pos2(left, lane.min.y + 18.0),
            pos2(right, lane.min.y + 22.0),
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

    // The ruler numbers, spaced so a label has room.
    let step = tick_step(span, rect.width());
    let fps = timeline.fps.max(1) as f32;
    let mut value = (timeline.start as f32 / step as f32).ceil() * step as f32;
    while value <= timeline.end as f32 {
        let x = x_of(value);
        painter.vline(
            x,
            egui::Rangef::new(ruler.min.y, ruler.min.y + 4.0),
            Stroke::new(1.0, theme::line()),
        );
        let text = if show_seconds {
            format!("{:.1}s", value / fps)
        } else {
            format!("{value:.0}")
        };
        painter.text(
            pos2(x + 2.0, ruler.max.y - 2.0),
            Align2::LEFT_BOTTOM,
            text,
            FontId::proportional(theme::FONT_SMALL - 1.0),
            theme::muted(),
        );
        value += step as f32;
    }

    // The blue playhead, with a small tab at the top.
    let playhead = Stroke::new(1.5, theme::accent());
    painter.vline(head, rect.y_range(), playhead);
    let tab = Rect::from_min_max(
        pos2(head - 4.0, rect.min.y),
        pos2(head + 4.0, rect.min.y + 7.0),
    );
    painter.rect_filled(tab, 1.0, theme::accent());

    if response.dragged() || response.clicked() {
        let x = response.interact_pointer_pos()?.x;
        let t = ((x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
        return Some(timeline.clamp(timeline.start as f32 + t * span));
    }
    None
}

/// A ruler step in frames that leaves at least 46 points between numbers.
fn tick_step(span: f32, width: f32) -> u32 {
    let wanted = (span * 46.0 / width.max(1.0)).max(1.0);
    for step in [1u32, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000] {
        if step as f32 >= wanted {
            return step;
        }
    }
    10_000
}

fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ruler_step_keeps_the_numbers_apart() {
        assert_eq!(tick_step(120.0, 900.0), 10);
        assert_eq!(tick_step(9.0, 900.0), 1);
        assert_eq!(tick_step(5000.0, 400.0), 1000);
    }

    #[test]
    fn a_group_name_is_capitalised() {
        assert_eq!(capitalise("buoyancy"), "Buoyancy");
        assert_eq!(capitalise(""), "");
    }
}
