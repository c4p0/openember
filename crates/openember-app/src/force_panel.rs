//! The Force node settings in the right panel.
//!
//! Only the rows the chosen kind reads are shown, so no field sits there doing
//! nothing: wind shows its direction, vortex its axis and radius, drag only its
//! strength, turbulence its strength and scale. The box, the centre and the
//! falloff are shared by every kind.

use egui::{RichText, Ui};
use openember_graph::{ForceKind, Graph, NodeId, NodeKind};
use openember_ui::theme;

/// Draws the selected Force node's settings. True when one was edited.
pub(crate) fn force_panel(
    ui: &mut Ui,
    id: NodeId,
    graph: &mut Graph,
    timeline: &mut openember_graph::Timeline,
    frame: u32,
) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Force(params) = &mut node.kind else {
        return false;
    };
    let mut changed = false;
    ui.label(
        RichText::new("Force")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::TEXT_SUBDUED),
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Kind")
                .size(theme::FONT_SMALL)
                .color(theme::TEXT_SUBDUED),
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
    }
    changed |= axes(ui, "Centre", &mut params.position);
    changed |= axes(ui, "Box", &mut params.size);
    changed |= number(ui, "Falloff", &mut params.falloff);
    ui.separator();
    if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
        changed = true;
    }
    changed
}

/// One labelled drag value.
fn number(ui: &mut Ui, label: &str, value: &mut f32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(theme::TEXT_SUBDUED),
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
