//! The Particle Emitter inspector: look, size over life and colour over life.
//!
//! The two over-life rows are widgets, not sliders: a curve with draggable
//! points for the size, and a ramp with draggable stops for the colour.

use egui::{Color32, RichText, Sense, Stroke, Ui, pos2};
use openember_graph::params::ParticleParams;
use openember_graph::{Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Draws the particle rows. True when something changed.
pub fn panel(ui: &mut Ui, graph: &mut Graph, id: NodeId, tab: usize) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::ParticleEmitter(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    match tab {
        0 => {
            section(ui, "Emission", "◇ puffs of fuel and heat");
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Burst size")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui
                    .add(egui::DragValue::new(&mut params.count).range(1..=20_000))
                    .changed();
            });
            changed |= row(ui, "Emission Rate", &mut params.rate, 1.0, 0.0..=10_000.0);
            changed |= row(ui, "Jitter Distance", &mut params.spread, 0.005, 0.0..=2.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Seed")
                        .size(theme::FONT_LABEL)
                        .color(theme::muted()),
                );
                ui.add_space(theme::SPACE_8);
                changed |= ui
                    .add(egui::DragValue::new(&mut params.seed).speed(1.0))
                    .changed();
            });
        }
        1 => {
            section(
                ui,
                "Transform",
                "◇ where the particle shape sits in the box",
            );
            for axis in 0..3 {
                changed |= row(
                    ui,
                    &format!("Position {}", ["X", "Y", "Z"][axis]),
                    &mut params.shape.position[axis],
                    0.02,
                    -10.0..=10.0,
                );
            }
            for axis in 0..3 {
                changed |= row(
                    ui,
                    &format!("Rotation {}", ["X", "Y", "Z"][axis]),
                    &mut params.shape.rotation[axis],
                    0.5,
                    -360.0..=360.0,
                );
            }
            changed |= row(ui, "Scale", &mut params.shape.scale, 0.01, 0.01..=10.0);
        }
        2 => {
            section(ui, "Freeze", "◇ frozen particles");
            ui.label(
                RichText::new("This particle emitter has no freeze controls in this build.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        3 => {
            section(ui, "Life", "◇ how long a puff lives");
            changed |= row(ui, "Lifetime limits", &mut params.life, 0.01, 0.05..=20.0);
        }
        4 => {
            section(ui, "Initial forces", "◇ speed at birth");
            changed |= row(
                ui,
                "Speed scale",
                &mut params.velocity_rate,
                0.02,
                0.0..=20.0,
            );
            for axis in 0..3 {
                changed |= row(
                    ui,
                    &format!("Velocity {}", ["X", "Y", "Z"][axis]),
                    &mut params.velocity[axis],
                    0.02,
                    -20.0..=20.0,
                );
            }
        }
        5 => {
            section(ui, "Active forces", "◇ drag and gravity over a life");
            changed |= row(ui, "Velocity damping", &mut params.drag, 0.01, 0.0..=10.0);
            changed |= row(
                ui,
                "Gravity multiplier",
                &mut params.gravity,
                0.01,
                -20.0..=20.0,
            );
        }
        6 => {
            section(ui, "Collisions", "◇ particle hits");
            ui.label(
                RichText::new("This particle emitter has no collision controls in this build.")
                    .size(theme::FONT_SMALL)
                    .color(theme::faint()),
            );
        }
        7 => {
            section(ui, "Shape", "◇ the size and edge of a puff");
            changed |= row(ui, "Size limits", &mut params.size, 0.002, 0.001..=1.0);
            changed |= row(ui, "Roundness", &mut params.roundness, 0.01, 0.0..=1.0);
            changed |= row(ui, "Sharpness", &mut params.sharpness, 0.01, 0.0..=1.0);
            changed |= render_row(ui, id, &mut params.render);
            ui.separator();
            ui.label(
                RichText::new("Size scale by life")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            changed |= curve(ui, &mut params.size_over_life);
        }
        8 => {
            section(ui, "Rendering", "◇ how a puff looks");
            ui.horizontal(|ui| {
                changed |= ui.checkbox(&mut params.lit, "Lighting").changed();
                changed |= ui.checkbox(&mut params.shadows, "Cast Shadows").changed();
            });
            changed |= row(
                ui,
                "Display scale multiplier",
                &mut params.size_scale,
                0.01,
                0.0..=4.0,
            );
            changed |= row(
                ui,
                "Emissive boost",
                &mut params.brightness,
                0.01,
                0.0..=8.0,
            );
            ui.separator();
            ui.label(
                RichText::new("Color over life")
                    .size(theme::FONT_LABEL)
                    .color(theme::muted()),
            );
            changed |= ramp(ui, params);
        }
        _ => {
            section(ui, "Injection", "◇ what each puff adds to the fields");
            changed |= row(ui, "Fuel", &mut params.fuel, 0.01, 0.0..=4.0);
            changed |= row(ui, "Temperature", &mut params.heat, 0.01, 0.0..=10.0);
        }
    }
    changed
}

/// The sprite or point render mode of the puffs.
fn render_row(ui: &mut Ui, id: NodeId, render: &mut openember_graph::ParticleRender) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Particles render type")
                .size(theme::FONT_LABEL)
                .color(theme::muted()),
        );
        ui.add_space(theme::SPACE_8);
        for mode in openember_graph::ParticleRender::ALL {
            if ui
                .selectable_label(*render == mode, mode.label())
                .on_hover_text(match mode {
                    openember_graph::ParticleRender::Sprite => "a soft camera-facing card",
                    openember_graph::ParticleRender::Point => "a hard little dot",
                })
                .clicked()
            {
                *render = mode;
                changed = true;
            }
        }
    });
    let _ = id;
    changed
}

/// A curve of four points, 0 at birth and 1 at death. Drag a point to move it.
fn curve(ui: &mut Ui, points: &mut [f32; 4]) -> bool {
    let width = ui.available_width().max(120.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 54.0), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, theme::surface_2());
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    let top = 1.5;
    let x_of = |index: usize| rect.min.x + 8.0 + index as f32 / 3.0 * (rect.width() - 16.0);
    let y_of =
        |value: f32| rect.max.y - 6.0 - (value / top).clamp(0.0, 1.0) * (rect.height() - 12.0);
    let mut changed = false;
    if let Some(at) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        {
            let index = ((at.x - rect.min.x - 8.0) / (rect.width() - 16.0) * 3.0)
                .round()
                .clamp(0.0, 3.0) as usize;
            let value = ((rect.max.y - 6.0 - at.y) / (rect.height() - 12.0) * top).clamp(0.0, top);
            if (points[index] - value).abs() > 1.0e-4 {
                points[index] = value;
                changed = true;
            }
        }
    }
    let line: Vec<_> = (0..4).map(|i| pos2(x_of(i), y_of(points[i]))).collect();
    painter.add(egui::Shape::line(
        line.clone(),
        Stroke::new(1.5, theme::accent()),
    ));
    for point in &line {
        painter.circle_filled(*point, 3.5, theme::text());
    }
    changed
}

/// A ramp of colour stops. Drag a stop along the bar; click a swatch to edit.
fn ramp(ui: &mut Ui, params: &mut ParticleParams) -> bool {
    let mut changed = false;
    let width = ui.available_width().max(120.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 22.0), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let bar = egui::Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + 12.0));
    let mut stops = params.colour_over_life.clone();
    stops.sort_by(|a, b| a.at.total_cmp(&b.at));
    for step in 0..24 {
        let a = step as f32 / 24.0;
        let b = (step + 1) as f32 / 24.0;
        let colour = mix(&stops, a);
        let left = bar.min.x + a * bar.width();
        let right = bar.min.x + b * bar.width();
        painter.rect_filled(
            egui::Rect::from_min_max(pos2(left, bar.min.y), pos2(right, bar.max.y)),
            0.0,
            Color32::from_rgb(
                (colour[0].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[1].clamp(0.0, 1.0) * 255.0) as u8,
                (colour[2].clamp(0.0, 1.0) * 255.0) as u8,
            ),
        );
    }
    painter.rect_stroke(
        bar,
        2.0,
        Stroke::new(1.0, theme::line()),
        egui::StrokeKind::Inside,
    );
    for stop in &stops {
        let x = bar.min.x + stop.at.clamp(0.0, 1.0) * bar.width();
        painter.add(egui::Shape::convex_polygon(
            vec![
                pos2(x, bar.max.y + 1.0),
                pos2(x - 4.0, bar.max.y + 7.0),
                pos2(x + 4.0, bar.max.y + 7.0),
            ],
            theme::text(),
            Stroke::NONE,
        ));
    }
    if let Some(at) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        let value = ((at.x - bar.min.x) / bar.width()).clamp(0.0, 1.0);
        if let Some(nearest) = params
            .colour_over_life
            .iter_mut()
            .min_by(|a, b| (a.at - value).abs().total_cmp(&(b.at - value).abs()))
            && (nearest.at - value).abs() > 1.0e-4
        {
            nearest.at = value;
            changed = true;
        }
    }
    ui.horizontal_wrapped(|ui| {
        for stop in params.colour_over_life.iter_mut() {
            let mut rgb = stop.rgb;
            if ui.color_edit_button_rgb(&mut rgb).changed() {
                stop.rgb = rgb;
                changed = true;
            }
        }
    });
    changed
}

/// The colour of the ramp at `at`.
fn mix(stops: &[openember_graph::params::ColourStop], at: f32) -> [f32; 3] {
    if stops.is_empty() {
        return [1.0; 3];
    }
    if at <= stops[0].at {
        return stops[0].rgb;
    }
    for pair in stops.windows(2) {
        if at <= pair[1].at {
            let span = (pair[1].at - pair[0].at).max(1.0e-5);
            let f = (at - pair[0].at) / span;
            return [
                pair[0].rgb[0] + (pair[1].rgb[0] - pair[0].rgb[0]) * f,
                pair[0].rgb[1] + (pair[1].rgb[1] - pair[0].rgb[1]) * f,
                pair[0].rgb[2] + (pair[1].rgb[2] - pair[0].rgb[2]) * f,
            ];
        }
    }
    stops[stops.len() - 1].rgb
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
