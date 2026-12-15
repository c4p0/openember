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
    if params.kind == ForceKind::Vorticles {
        match tab {
            0 => {
                section(ui, "Main", "◇ vorticle count and seed");
                changed |= kind_row(ui, id, params);
                changed |= count(ui, "Vorticles count", &mut params.vorticles);
                changed |= count(ui, "Vorticles seed", &mut params.seed);
            }
            1 => {
                section(ui, "Transform", "◇ scale of the force box");
                changed |= axes(ui, "Scale", &mut params.size);
            }
            2 => {
                section(ui, "Position", "◇ centre of the force box");
                changed |= axes(ui, "Position", &mut params.position);
            }
            3 => {
                section(ui, "Orientation", "◇ turn of the force box");
                changed |= axes(ui, "Rotation", &mut params.rotation);
            }
            4 => {
                section(ui, "Life", "◇ vorticle spin");
                changed |= number(ui, "Spin", &mut params.spin);
            }
            5 => {
                section(ui, "Force", "◇ strength, falloff and mask");
                changed |= number(ui, "Strength", &mut params.strength);
                changed |= falloff_rows(ui, id, params);
                changed |= mask_rows(ui, params);
                if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
                    changed = true;
                }
            }
            _ => {
                section(ui, "Size", "◇ vorticle radius");
                changed |= number(ui, "Size", &mut params.vorticle_size);
            }
        }
        return changed;
    }
    if tab == 1 {
        section(ui, "Transform", "◇ where the force sits in the box");
        changed |= axes(ui, "Position", &mut params.position);
        changed |= axes(ui, "Rotation", &mut params.rotation);
        changed |= axes(ui, "Scale", &mut params.size);
        return changed;
    }
    if params.kind == ForceKind::Line {
        match tab {
            0 => {
                section(ui, "General", "◇ direction, length and strength");
                changed |= kind_row(ui, id, params);
                changed |= axes(ui, "Direction", &mut params.direction);
                changed |= number(ui, "Segment length", &mut params.length);
                changed |= number(ui, "Radius", &mut params.radius);
                changed |= number(ui, "Push Strength", &mut params.strength);
                if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
                    changed = true;
                }
            }
            2 => {
                section(ui, "Chaos", "◇ falloff of the line force");
                changed |= falloff_rows(ui, id, params);
            }
            _ => {
                section(ui, "Masking", "◇ channels the force may touch");
                changed |= mask_rows(ui, params);
            }
        }
        return changed;
    }
    section(ui, "General", "◇ the force and its region");
    changed |= kind_row(ui, id, params);
    match params.kind {
        ForceKind::Wind => {
            changed |= axes(ui, "Direction", &mut params.direction);
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Vortex => {
            changed |= axes(ui, "Axis", &mut params.axis);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Push Strength", &mut params.strength);
            changed |= number(ui, "Pull", &mut params.pull);
        }
        ForceKind::Drag => {
            changed |= number(ui, "Strength", &mut params.strength);
        }
        ForceKind::Turbulence => {
            changed |= number(ui, "Strength", &mut params.strength);
            changed |= number(ui, "Scale", &mut params.scale);
            changed |= number(ui, "Animation speed", &mut params.speed);
            changed |= count(ui, "Octaves", &mut params.octaves);
            changed |= count(ui, "Seed", &mut params.seed);
        }
        ForceKind::Toroidal => {
            changed |= axes(ui, "Axis", &mut params.axis);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Swirl", &mut params.swirl);
            changed |= number(ui, "Pull", &mut params.pull);
            changed |= number(ui, "Push Strength", &mut params.strength);
        }
        ForceKind::Point => {
            changed |= axes(ui, "Position", &mut params.position);
            changed |= number(ui, "Radius", &mut params.radius);
            changed |= number(ui, "Push Strength", &mut params.strength);
            changed |= number(ui, "Pull", &mut params.pull);
        }
        ForceKind::VectorField => {
            changed |= number(ui, "Strength", &mut params.strength);
            changed |= number(ui, "Size", &mut params.scale);
            changed |= count(ui, "Seed", &mut params.seed);
        }
        ForceKind::Line | ForceKind::Vorticles => {}
    }
    changed |= falloff_rows(ui, id, params);
    changed |= mask_rows(ui, params);
    if crate::keyed_params::force_key_rows(ui, timeline, frame, params) {
        changed = true;
    }
    changed
}

/// The force kind dropdown.
fn kind_row(ui: &mut Ui, id: NodeId, params: &mut openember_graph::ForceParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Mode")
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
    changed
}

/// Falloff strength and curve.
fn falloff_rows(ui: &mut Ui, id: NodeId, params: &mut openember_graph::ForceParams) -> bool {
    let mut changed = number(ui, "Falloff", &mut params.falloff);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Inverse falloff")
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

/// Channel mask rows: velocity X/Y/Z, temperature and smoke.
fn mask_rows(ui: &mut Ui, params: &mut openember_graph::ForceParams) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Velocity")
                .size(theme::FONT_SMALL)
                .color(theme::muted()),
        );
        for axis in 0..3 {
            changed |= ui
                .checkbox(&mut params.mask.velocity[axis], ["X", "Y", "Z"][axis])
                .changed();
        }
    });
    changed |= ui
        .checkbox(&mut params.mask.temperature, "Temperature")
        .changed();
    changed |= ui
        .checkbox(&mut params.mask.density, "Smoke mask")
        .changed();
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
