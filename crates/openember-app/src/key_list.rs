//! The per-node key list beside the curve editor.
//!
//! The left side of the Curves window lists the keyed parameters of the node
//! the timeline tree has picked, one line per key with its frame and value.
//! A click on a key moves the playhead to that frame and the cross removes
//! that one key. The frames are laid out on the same scale as the timeline
//! track, so the list and the track agree on where a frame sits.
//!
//! The timeline bar and the curve window draw in different places, so the two
//! talk through two small egui channels: the bar publishes the picked node's
//! paths, and the list asks the bar for a seek or a delete. The bar drains the
//! asks and turns them into the timeline actions the app already applies.

use egui::{Align2, FontId, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::{Key, Timeline};
use openember_ui::theme;

/// Width of the list in points.
pub const WIDTH: f32 = 268.0;
/// Height of the frame ruler above the rows.
const RULER: f32 = 16.0;

/// One keyed parameter of the picked node.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Parameter path, for example `sim.buoyancy`.
    pub path: String,
    /// Short name for the row.
    pub label: String,
    /// The keys, sorted by frame.
    pub keys: Vec<Key>,
}

/// Something the list asks the timeline bar to do on the next frame.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Move the playhead to this frame.
    Seek(u32),
    /// Remove this one key.
    Remove { path: String, frame: u32 },
}

/// What the bar tells the list about the picked node.
#[derive(Clone, Default)]
struct Picked {
    paths: Vec<&'static str>,
    pixels_per_frame: f32,
}

fn queue_id() -> egui::Id {
    egui::Id::unique("openember_key_list_requests")
}

fn picked_id() -> egui::Id {
    egui::Id::unique("openember_key_list_picked")
}

/// The rows for one node: only its paths, only the paths that hold keys, and
/// every path sorted by frame.
pub fn rows(timeline: &Timeline, paths: &[&str]) -> Vec<Row> {
    let mut rows = Vec::new();
    for path in paths {
        let keys = timeline.keys_of(path);
        if keys.is_empty() {
            continue;
        }
        rows.push(Row {
            path: (*path).to_string(),
            label: label_of(path),
            keys,
        });
    }
    rows
}

/// A short name for a path: the last segment, with its first letter up.
pub fn label_of(path: &str) -> String {
    let last = path.rsplit('.').next().unwrap_or(path);
    let mut chars = last.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Removes one key and says whether it was there. The other keys of the same
/// path stay where they are.
pub fn remove(timeline: &mut Timeline, path: &str, frame: u32) -> bool {
    timeline.remove_key(path, frame)
}

/// The bar publishes the picked node's paths and the track scale each frame.
pub fn publish(ctx: &egui::Context, paths: &[&'static str], pixels_per_frame: f32) {
    let picked = Picked {
        paths: paths.to_vec(),
        pixels_per_frame,
    };
    ctx.data_mut(|data| data.insert_temp(picked_id(), picked));
}

/// The paths the bar published, or an empty list before the first frame.
pub fn picked(ctx: &egui::Context) -> (Vec<&'static str>, f32) {
    ctx.data(|data| data.get_temp::<Picked>(picked_id()))
        .map(|picked| (picked.paths, picked.pixels_per_frame))
        .unwrap_or((Vec::new(), 1.0))
}

/// Asks the bar for a seek or a delete at the end of this frame.
pub fn ask(ctx: &egui::Context, request: Request) {
    ctx.data_mut(|data| {
        let mut queue = data
            .get_temp::<Vec<Request>>(queue_id())
            .unwrap_or_default();
        queue.push(request);
        data.insert_temp(queue_id(), queue);
    });
}

/// Takes every ask since the last frame. The bar calls this once a frame.
pub fn take(ctx: &egui::Context) -> Vec<Request> {
    ctx.data_mut(|data| data.remove_temp::<Vec<Request>>(queue_id()))
        .unwrap_or_default()
}

/// Draws the list. The left edge of the Curves window holds it.
pub fn panel(ui: &mut Ui, timeline: &mut Timeline, frame: u32) {
    let (paths, pixels_per_frame) = picked(ui.ctx());
    let rows = rows(timeline, &paths);
    let key_count: usize = rows.iter().map(|row| row.keys.len()).sum();
    ui.label(
        RichText::new("Keys")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(if paths.is_empty() {
            "pick a node in the timeline tree".to_string()
        } else if rows.is_empty() {
            "no keys on this node yet".to_string()
        } else {
            format!("{} parameter(s), {key_count} key(s)", rows.len())
        })
        .size(theme::FONT_SMALL)
        .color(theme::muted()),
    );
    ui.add_space(2.0);
    ruler(ui, timeline, frame, pixels_per_frame);
    ui.add_space(2.0);
    egui::ScrollArea::vertical()
        .id_salt("openember_key_list")
        .max_height(300.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for row in &rows {
                ui.label(
                    RichText::new(&row.label)
                        .size(theme::FONT_SMALL)
                        .color(theme::text()),
                )
                .on_hover_text(row.path.as_str());
                for key in &row.keys {
                    key_line(ui, &row.path, key, frame, pixels_per_frame);
                }
                ui.add_space(3.0);
            }
        });
}

/// The frame ruler: a tick every step frames, and the playhead in accent.
fn ruler(ui: &mut Ui, timeline: &Timeline, frame: u32, pixels_per_frame: f32) {
    let width = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, RULER), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::surface_2());
    let step = tick_step(pixels_per_frame);
    let mut at = timeline.start;
    while at <= timeline.end {
        let x = rect.min.x + at as f32 * pixels_per_frame;
        if x > rect.max.x {
            break;
        }
        painter.vline(
            x,
            egui::Rangef::new(rect.min.y, rect.min.y + 4.0),
            Stroke::new(1.0, theme::line()),
        );
        if x + 12.0 <= rect.max.x {
            painter.text(
                pos2(x + 2.0, rect.max.y - 1.0),
                Align2::LEFT_BOTTOM,
                format!("{at}"),
                FontId::monospace(theme::FONT_SMALL - 1.0),
                theme::muted(),
            );
        }
        at += step;
    }
    let head = rect.min.x + frame as f32 * pixels_per_frame;
    if head >= rect.min.x && head <= rect.max.x {
        painter.vline(head, rect.y_range(), Stroke::new(1.0, theme::accent()));
    }
}

/// One key: its frame, its value, a cross to remove it and a click to go there.
fn key_line(ui: &mut Ui, path: &str, key: &Key, frame: u32, pixels_per_frame: f32) {
    let here = key.frame == frame;
    let colour = if here {
        theme::accent()
    } else {
        theme::muted()
    };
    ui.horizontal(|ui| {
        // A slim strip: where this key sits on the track, at the track scale.
        let (strip, _) = ui.allocate_exact_size(egui::vec2(26.0, 14.0), Sense::hover());
        let painter = ui.painter_at(strip);
        painter.rect_filled(strip, 1.0, theme::surface_3());
        let left = strip.min.x + 2.0;
        let room = strip.width() - 4.0;
        if pixels_per_frame > 0.0 {
            let x = left + key.frame as f32 * pixels_per_frame;
            if x <= strip.max.x - 2.0 {
                painter.vline(x, strip.y_range(), Stroke::new(1.0, theme::accent_deep()));
            } else {
                painter.text(
                    pos2(strip.max.x - 2.0, strip.center().y),
                    Align2::RIGHT_CENTER,
                    "·",
                    FontId::proportional(10.0),
                    theme::faint(),
                );
            }
        }
        let _ = room;
        let text = format!("{:>4}  {:>9.4}", key.frame, key.value);
        if ui
            .add(
                egui::Button::new(RichText::new(text).size(theme::FONT_SMALL).monospace())
                    .frame(false),
            )
            .on_hover_text("click to move the playhead to this key")
            .clicked()
        {
            ask(ui.ctx(), Request::Seek(key.frame));
        }
        if openember_ui::icons::small_icon_button(
            ui,
            "x",
            12.0,
            theme::muted(),
            &format!("delete the key on frame {}", key.frame),
        )
        .clicked()
        {
            ask(
                ui.ctx(),
                Request::Remove {
                    path: path.to_string(),
                    frame: key.frame,
                },
            );
        }
        ui.label(
            RichText::new(key.interpolation.label())
                .size(theme::FONT_SMALL)
                .color(colour),
        );
    });
}

/// A ruler step in frames that leaves at least 46 points between numbers.
pub fn tick_step(pixels_per_frame: f32) -> u32 {
    let wanted = (46.0 / pixels_per_frame.max(1.0 / 512.0)).max(1.0);
    for step in [1u32, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000] {
        if step as f32 >= wanted {
            return step;
        }
    }
    10_000
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::Timeline;

    /// A timeline with keys on three parameters, out of frame order.
    fn scene() -> Timeline {
        let mut timeline = Timeline::default();
        timeline.set_key("sim.buoyancy", 90, 1.5);
        timeline.set_key("sim.buoyancy", 0, 0.5);
        timeline.set_key("sim.buoyancy", 30, 1.0);
        timeline.set_key("emitter.fuel", 10, 2.0);
        timeline.set_key("render.exposure", 5, 3.0);
        timeline
    }

    #[test]
    fn only_the_picked_nodes_paths_come_out() {
        let timeline = scene();
        let sim: Vec<&str> = crate::keyed_params::SIM
            .iter()
            .map(|(path, _)| *path)
            .collect();
        let listed = rows(&timeline, &sim);
        assert_eq!(listed.len(), 1, "one keyed path on the node");
        assert_eq!(listed[0].path, "sim.buoyancy");
        assert_eq!(listed[0].label, "Buoyancy");
        assert_eq!(listed[0].keys.len(), 3);
        // A path the node does not own never comes out.
        assert!(!listed.iter().any(|row| row.path == "emitter.fuel"));
        // A node with no keys gives no rows.
        assert!(rows(&timeline, &["sim.cooling"]).is_empty());
    }

    #[test]
    fn the_keys_come_out_sorted_by_frame() {
        let timeline = scene();
        let rows = rows(&timeline, &["sim.buoyancy"]);
        let frames: Vec<u32> = rows[0].keys.iter().map(|key| key.frame).collect();
        assert_eq!(frames, vec![0, 30, 90]);
        let values: Vec<f32> = rows[0].keys.iter().map(|key| key.value).collect();
        assert_eq!(values, vec![0.5, 1.0, 1.5]);
    }

    #[test]
    fn deleting_a_key_removes_exactly_that_row() {
        let mut timeline = scene();
        assert!(remove(&mut timeline, "sim.buoyancy", 30));
        let listed = rows(&timeline, &["sim.buoyancy", "emitter.fuel"]);
        let buoyancy = listed
            .iter()
            .find(|row| row.path == "sim.buoyancy")
            .expect("the buoyancy row");
        let frames: Vec<u32> = buoyancy.keys.iter().map(|key| key.frame).collect();
        assert_eq!(frames, vec![0, 90], "only frame 30 went");
        // The other parameter keeps its key.
        let fuel = listed
            .iter()
            .find(|row| row.path == "emitter.fuel")
            .expect("the fuel row");
        assert_eq!(fuel.keys.len(), 1);
        // Removing a key twice is not a change the second time.
        assert!(!remove(&mut timeline, "sim.buoyancy", 30));
    }

    #[test]
    fn the_ruler_step_follows_the_track_scale() {
        // A wide track: a number every ten frames reads well.
        assert_eq!(tick_step(4.0), 20);
        assert_eq!(tick_step(8.0), 10);
        // A narrow track spreads the numbers out.
        assert_eq!(tick_step(0.5), 100);
    }
}
