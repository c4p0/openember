//! The Force node settings in the right panel.
//!
//! Only the rows the chosen kind reads are shown, so no field sits there doing
//! nothing: wind shows its direction, vortex its axis and radius, drag only its
//! strength, turbulence its strength and scale. The box, the centre and the
//! falloff are shared by every kind.

use egui::{RichText, Ui};
use openember_graph::{ForceFalloff, ForceKind, Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Draws the selected Force node's settings. True when one was edited.
pub(crate) fn force_panel(
    ui: &mut Ui,
    id: NodeId,
    graph: &mut Graph,
    timeline: &mut openember_graph::Timeline,
    frame: u32,
    tab: usize,
) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Force(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    if tab == 1 {
        section(ui, "Shapes", "◇ the region the force fills");
        changed |= axes(ui, "Centre", &mut params.position);
        changed |= axes(ui, "Box", &mut params.size);
        return changed;
    }
    if tab == 2 {
        section(ui, "Output", "◇ timed keys on the force strength");
        if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
            changed = true;
        }
        return changed;
    }
    ui.label(
        RichText::new("Force")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::muted()),
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Kind")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt(("force_kind", id.to_string()))
            .selected_text(params.kind.label())
            .show_ui(ui, |ui| {
                for kind in ForceKind::ALL {
                    if ui
                        .selectable_label(params.kind == kind, kind.label())
                        .clicked()
                    {
                        params.kind = kind;
                        changed = true;
                    }
                }
            });
    });
    match params.kind {
        ForceKind::Wind => {
            changed |= axes(ui, "Direction", &mut params.direction);
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Vortex => {
            changed |= axes(ui, "Axis", &mut params.axis);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Strength", &mut params.strength);
            changed |= number(ui, "Pull", &mut params.pull);
        }
        ForceKind::Drag => {
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Turbulence => {
            changed |= number(ui, "Strength", &mut params.strength);
            changed |= number(ui, "Scale", &mut params.scale);
        }
        ForceKind::Line => {
            changed |= axes(ui, "Direction", &mut params.direction);
            changed |= number(ui, "Length", &mut params.length);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Toroidal => {
            changed |= axes(ui, "Axis", &mut params.axis);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Swirl", &mut params.swirl);
            changed |= number(ui, "Pull", &mut params.pull);
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Point => {
            changed |= axes(ui, "Centre", &mut params.position);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Pull", &mut params.pull);
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::VectorField => {
            changed |= number(ui, "Strength", &mut params.strength);
            changed |= number(ui, "Scale", &mut params.scale);
            changed |= count(ui, "Seed", &mut params.seed);
        }
        ForceKind::Vorticles => {
            changed |= count(ui, "Count", &mut params.vorticles);
            changed |= number(ui, "Size", &mut params.vorticle_size);
            changed |= number(ui, "Spin", &mut params.spin);
            changed |= number(ui, "Strength", &mut params.strength);
            changed |= count(ui, "Seed", &mut params.seed);
        }
    }
    changed |= number(ui, "Falloff", &mut params.falloff);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Falloff curve")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        egui::ComboBox::from_id_salt(("force_falloff", id.to_string()))
            .selected_text(params.falloff_mode.label())
            .show_ui(ui, |ui| {
                for mode in ForceFalloff::ALL {
                    if ui
                        .selectable_label(params.falloff_mode == mode, mode.label())
                        .clicked()
                    {
                        params.falloff_mode = mode;
                        changed = true;
                    }
                }
            });
    });
    changed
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

/// One labelled drag value.
/// A whole-number row, for counts.
fn count(ui: &mut Ui, label: &str, value: &mut u32) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let changed = ui
        .horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(theme::FONT_SMALL)
                    .color(theme::muted()),
            );
            ui.add(egui::DragValue::new(value).range(1..=64)).changed()
        })
        .inner;
    openember_ui::details::chip(ui, label);
    changed
}

fn number(ui: &mut Ui, label: &str, value: &mut f32) -> bool {
    if !openember_ui::details::row_visible(ui, label) {
        return false;
    }
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        changed = ui.add(egui::DragValue::new(value).speed(0.01)).changed();
    });
    changed
}

/// Three rows for one vector.
fn axes(ui: &mut Ui, label: &str, value: &mut [f32; 3]) -> bool {
    let mut changed = false;
    for (axis, item) in ["x", "y", "z"].iter().zip(value.iter_mut()) {
        changed |= number(ui, &format!("{label} {axis}"), item);
    }
    changed
}
