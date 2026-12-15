//! The colour inspector: the ramp bar with its stops, the map and the adjust.

use egui::{Color32, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::params::{ColourRampParams, RampChannel};
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Draws the rows for a colour node. True when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let pinned = target_name(graph, id);
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let mut changed = false;
    match &mut node.kind {
        NodeKind::ColourRamp(params) => {
            if tab == 1 {
                section(ui, "Output", "▣ channel and strength of the ramp");
                changed |= channel_row(ui, id, &mut params.channel);
                if params.channel == RampChannel::Age {
                    changed |= ui
                        .checkbox(&mut params.age_field, "Read the smoke age field")
                        .on_hover_text(
                            "Off, the Age channel reads the height in the box. On, it reads \
                             how long the smoke has burned.",
                        )
                        .changed();
                }
                changed |= row(ui, "Strength", &mut params.strength, 0.01, 0.0..=4.0);
                ui.label(
                    RichText::new(format!(
                        "in {} positions, reads {}",
                        params.stops.len(),
                        if params.channel == RampChannel::Age && params.age_field {
                            "the smoke age field"
                        } else {
                            params.channel.name()
                        }
                    ))
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
                );
            } else {
                section(ui, "Colour Ramp", "▣ stops that colour the render");
                changed |= ramp_bar(ui, id, params);
                changed |= stop_rows(ui, id, params);
            }
        }
        NodeKind::GradientMap(params) => {
            section(ui, "Gradient Map", "▣ turns a ramp onto the volume");
            if tab == 1 {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Invert")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    ui.add_space(theme::SPACE_8);
                    changed |= ui.checkbox(&mut params.invert, "").changed();
                });
            } else {
                changed |= row(ui, "Strength", &mut params.strength, 0.01, 0.0..=4.0);
                ui.label(
                    RichText::new("Wire a Colour Ramp in, then this node into the Render.")
                        .size(theme::FONT_SMALL)
                        .color(theme::faint()),
                );
            }
        }
        NodeKind::ColourAdjust(params) => {
            section(
                ui,
                "Colour Adjust",
                "▣ hue, saturation, brightness, contrast",
            );
            match tab {
                2 => {
                    changed |= row(ui, "Strength", &mut params.strength, 0.01, 0.0..=1.0);
                    if params.is_identity() {
                        ui.label(
                            RichText::new("No change on this setting.")
                                .size(theme::FONT_SMALL)
                                .color(theme::faint()),
                        );
                    }
                }
                1 => {
                    changed |= row(ui, "Brightness", &mut params.brightness, 0.01, 0.0..=2.0);
                    changed |= row(ui, "Contrast", &mut params.contrast, 0.01, 0.0..=2.0);
                }
                _ => {
                    changed |= row(ui, "Hue", &mut params.hue, 0.5, -180.0..=180.0);
                    changed |= row(ui, "Saturation", &mut params.saturation, 0.01, 0.0..=2.0);
                }
            }
        }
        NodeKind::Colour(params) => {
            if tab == 1 {
                section(ui, "Output", "▣ turn the colour on or off");
                if ui.checkbox(&mut params.enabled, "Enabled").changed() {
                    changed = true;
                }
            } else {
                section(ui, "Color", "▣ one flat colour for the shading");
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Color")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    ui.add_space(theme::SPACE_8);
                    changed |= ui.color_edit_button_rgb(&mut params.color).changed();
                });
            }
        }
        NodeKind::ColourSelector(params) => {
            if tab == 1 {
                section(ui, "Output", "▣ turn the selector on or off");
                if ui.checkbox(&mut params.enabled, "Enabled").changed() {
                    changed = true;
                }
            } else {
                section(ui, "Color: Selector", "▣ one colour picked from a ramp");
                ui.label(
                    RichText::new(
                        "Wire a Color Ramp into the Gradient input to replace the fixed ramp.",
                    )
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
                );
                changed |= row(ui, "Position", &mut params.position, 0.01, 0.0..=1.0);
                let picked = params.sample();
                let mut shown = picked;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Picked")
                            .size(theme::FONT_LABEL)
                            .color(theme::muted()),
                    );
                    ui.add_space(theme::SPACE_8);
                    let _ = ui.color_edit_button_rgb(&mut shown);
                });
            }
        }
        _ => return false,
    }
    if let Some(name) = pinned {
        ui.label(
            RichText::new(format!("Wired into: {name}"))
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
    } else {
        ui.label(
            RichText::new("Wire the Colour output into the Render's Colour input.")
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
    }
    changed
}

/// The gradient bar: the ramp itself, with a marker on every stop that can be
/// dragged along it.
fn ramp_bar(ui: &mut Ui, id: NodeId, params: &mut ColourRampParams) -> bool {
    let mut changed = false;
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 26.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface_2());
    let slices = 48;
    for slice in 0..slices {
        let t0 = slice as f32 / slices as f32;
        let t1 = (slice + 1) as f32 / slices as f32;
        let colour = params.sample(t0 + (t1 - t0) * 0.5);
        let left = rect.min.x + rect.width() * t0;
        let right = rect.min.x + rect.width() * t1;
        painter.rect_filled(
            egui::Rect::from_min_max(pos2(left, rect.min.y), pos2(right, rect.max.y)),
            0.0,
            Color32::from_rgb(
                (colour[0].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[1].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[2].clamp(0.0, 1.0) * 255.0) as u8,
            ),
        );
    }
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    // Markers below the bar, one per stop, dragged to move the stop.
    let handle = rect.max.y + 8.0;
    for index in 0..params.stops.len() {
        let at = params.stops[index].at.clamp(0.0, 1.0);
        let x = rect.min.x + rect.width() * at;
        let hit = egui::Rect::from_center_size(pos2(x, rect.max.y), egui::vec2(11.0, 11.0));
        let response = ui.interact(
            hit,
            ui.scope_id().with(("ramp_stop", id.0, index)),
            Sense::drag(),
        );
        if response.dragged()
            && let Some(pointer) = ui.ctx().pointer_interact_pos()
        {
            let next = ((pointer.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
            if (params.stops[index].at - next).abs() > 1.0e-4 {
                params.stops[index].at = next;
                changed = true;
            }
        }
        let colour = params.stops[index].color;
        let fill = Color32::from_rgb(
            (colour[0].clamp(0.0, 1.0) * 255.0) as u8,
            (colour[1].clamp(0.0, 1.0) * 255.0) as u8,
            (colour[2].clamp(0.0, 1.0) * 255.0) as u8,
        );
        painter.circle(
            pos2(x, handle - 8.0),
            5.0,
            fill,
            Stroke::new(1.0, theme::text().gamma_multiply(0.7)),
        );
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.button("Add stop").clicked() {
            params.add_stop();
            changed = true;
        }
        if params.stops.len() > 2 && ui.button("Remove last").clicked() {
            params.remove_stop(params.stops.len() - 1);
            changed = true;
        }
    });
    changed
}

/// One row per stop: where it sits and its colour.
fn stop_rows(ui: &mut Ui, id: NodeId, params: &mut ColourRampParams) -> bool {
    // Keep the rows in ramp order so dragging one stop does not jump the list.
    params.stops.sort_by(|a, b| a.at.total_cmp(&b.at));
    let mut changed = false;
    let mut remove = None;
    let count = params.stops.len();
    for (index, stop) in params.stops.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Stop {}", index + 1))
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            ui.add_space(theme::SPACE_8);
            changed |= ui
                .add(
                    egui::DragValue::new(&mut stop.at)
                        .speed(0.01)
                        .range(0.0..=1.0),
                )
                .changed();
            ui.add_space(theme::SPACE_8);
            changed |= ui.color_edit_button_rgb(&mut stop.color).changed();
            if count > 2
                && ui
                    .small_button("×")
                    .on_hover_text("Remove this stop")
                    .clicked()
            {
                remove = Some(index);
            }
        });
    }
    if let Some(index) = remove {
        params.remove_stop(index);
        changed = true;
    }
    let _ = id;
    changed
}

fn channel_row(ui: &mut Ui, id: NodeId, channel: &mut RampChannel) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Reads")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        egui::ComboBox::from_id_salt(("colour_channel", id.to_string()))
            .selected_text(channel.name())
            .width(140.0)
            .show_ui(ui, |ui| {
                for each in RampChannel::all() {
                    if ui
                        .selectable_label(*channel == each, each.label())
                        .clicked()
                    {
                        *channel = each;
                        changed = true;
                    }
                }
            });
    });
    changed
}

/// Name of the node this colour node feeds, if any.
fn target_name(graph: &Graph, id: NodeId) -> Option<String> {
    graph
        .links()
        .iter()
        .find(|link| link.from.node == id)
        .and_then(|link| graph.node(link.to.node))
        .map(|node| node.name.clone())
}

fn section(ui: &mut Ui, title: &str, hint: &str) {
    ui.separator();
    ui.label(
        RichText::new(title)
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.label(
        RichText::new(hint)
            .size(theme::FONT_SMALL)
            .color(theme::faint()),
    );
}

fn row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    speed: f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        let changed = ui
            .add(egui::DragValue::new(value).speed(speed).range(range))
            .changed();
        openember_ui::details::chip(ui, label);
        changed
    })
    .inner
}
