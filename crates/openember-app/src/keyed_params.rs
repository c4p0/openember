//! Keyed numeric parameters: the rows, the diamond buttons and the values.

use egui::{RichText, Ui};
use openember_core::SimParams;
use openember_graph::{ForceParams, Graph, NodeId, NodeKind, Timeline};
use openember_render::{LookSettings, RenderSettings};
use openember_ui::RenderKnobs;
use openember_ui::theme;

/// Simulation paths the inspector can key.
pub const SIM: [(&str, &str); 8] = [
    ("sim.buoyancy", "Buoyancy"),
    ("sim.vorticity", "Vorticity"),
    ("sim.gravity[0]", "Gravity x"),
    ("sim.gravity[1]", "Gravity y"),
    ("sim.gravity[2]", "Gravity z"),
    ("sim.dt", "dt (s)"),
    ("sim.cooling", "Cooling"),
    ("sim.turbulence", "Turbulence"),
];

/// Render paths the inspector can key.
pub const RENDER: [(&str, &str); 6] = [
    ("render.exposure", "Exposure"),
    ("render.bloom_strength", "Bloom"),
    ("render.bloom_threshold", "Bloom threshold"),
    ("render.smoke_sigma", "Smoke sigma"),
    ("render.emission", "Emission"),
    ("render.fire_threshold", "Fire threshold"),
];

/// The simulation field behind a path.
pub fn sim_field<'a>(sim: &'a mut SimParams, path: &str) -> Option<&'a mut f32> {
    Some(match path {
        "sim.buoyancy" => &mut sim.buoyancy,
        "sim.vorticity" => &mut sim.vorticity,
        "sim.gravity[0]" => &mut sim.gravity[0],
        "sim.gravity[1]" => &mut sim.gravity[1],
        "sim.gravity[2]" => &mut sim.gravity[2],
        "sim.dt" => &mut sim.dt,
        "sim.cooling" => &mut sim.cooling,
        "sim.turbulence" => &mut sim.turbulence,
        _ => return None,
    })
}

/// The render field behind a path.
pub fn render_field<'a>(render: &'a mut RenderKnobs, path: &str) -> Option<&'a mut f32> {
    Some(match path {
        "render.exposure" => &mut render.exposure,
        "render.bloom_strength" => &mut render.bloom,
        "render.bloom_threshold" => &mut render.bloom_threshold,
        "render.smoke_sigma" => &mut render.smoke_sigma,
        "render.emission" => &mut render.emission,
        "render.fire_threshold" => &mut render.fire_threshold,
        _ => return None,
    })
}

/// The collider fields a curve can drive, by path.
pub fn collider_field<'a>(
    collider: &'a mut openember_graph::ColliderParams,
    path: &str,
) -> Option<&'a mut f32> {
    Some(match path {
        "collider.position.0" => &mut collider.position[0],
        "collider.position.1" => &mut collider.position[1],
        "collider.position.2" => &mut collider.position[2],
        "collider.size.0" => &mut collider.size[0],
        "collider.size.1" => &mut collider.size[1],
        "collider.size.2" => &mut collider.size[2],
        "collider.rotation.0" => &mut collider.rotation[0],
        "collider.rotation.1" => &mut collider.rotation[1],
        "collider.rotation.2" => &mut collider.rotation[2],
        "collider.bounce" => &mut collider.bounce,
        "collider.friction" => &mut collider.friction,
        _ => return None,
    })
}

/// Collider paths the inspector can key.
pub const COLLIDER: [(&str, &str); 11] = [
    ("collider.position.0", "Collider x"),
    ("collider.position.1", "Collider y"),
    ("collider.position.2", "Collider z"),
    ("collider.size.0", "Collider size x"),
    ("collider.size.1", "Collider size y"),
    ("collider.size.2", "Collider size z"),
    ("collider.rotation.0", "Collider pitch"),
    ("collider.rotation.1", "Collider yaw"),
    ("collider.rotation.2", "Collider roll"),
    ("collider.bounce", "Bounce"),
    ("collider.friction", "Friction"),
];

/// Writes every keyed value into the live values for one frame.
pub fn apply(
    timeline: &Timeline,
    frame: u32,
    sim: &mut SimParams,
    render: &mut RenderKnobs,
    look: &mut LookSettings,
) {
    let at = frame as f32;
    for (path, _) in SIM {
        if let Some(value) = timeline.value(path, at)
            && let Some(field) = sim_field(sim, path)
        {
            *field = value;
        }
    }
    for (path, _) in RENDER {
        if let Some(value) = timeline.value(path, at)
            && let Some(field) = render_field(render, path)
        {
            *field = value;
        }
    }
    look.exposure = render.exposure;
    look.bloom = render.bloom;
    look.bloom_threshold = render.bloom_threshold;
}

/// Writes the keyed render values into the exporter's settings.
pub fn apply_render_settings(timeline: &Timeline, frame: u32, render: &mut RenderSettings) {
    let at = frame as f32;
    if let Some(value) = timeline.value("render.exposure", at) {
        render.exposure = value;
    }
    if let Some(value) = timeline.value("render.bloom_strength", at) {
        render.bloom = value;
    }
    if let Some(value) = timeline.value("render.bloom_threshold", at) {
        render.bloom_threshold = value;
    }
    if let Some(value) = timeline.value("render.smoke_sigma", at) {
        render.smoke_sigma = value;
    }
    if let Some(value) = timeline.value("render.emission", at) {
        render.emission = value;
    }
    if let Some(value) = timeline.value("render.fire_threshold", at) {
        render.fire_threshold = value;
    }
}

/// The keyed rows for the inspector. True when a key was added or removed.
pub fn panel(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    sim: &mut SimParams,
    render: &mut RenderKnobs,
) -> bool {
    let mut changed = false;
    ui.label(
        RichText::new("Keyframes")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::TEXT_SUBDUED),
    );
    for (path, label) in SIM {
        if let Some(field) = sim_field(sim, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    for (path, label) in RENDER {
        if let Some(field) = render_field(render, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

/// The keyed rows for one Shape node: its placement and its injection gain.
///
/// These use the same keys as every other animated value, so they share the
/// diamonds, the linear/smooth/step curve kinds and the scene file.
pub fn shape_key_rows(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    graph: &mut Graph,
    id: NodeId,
) -> bool {
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Shape(shape) = &mut node.kind else {
        return false;
    };
    ui.separator();
    ui.label(
        RichText::new("Shape")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::TEXT_SUBDUED),
    );
    ui.label(
        RichText::new("◇ keys placement, scale and gain on the timeline")
            .size(theme::FONT_SMALL)
            .color(theme::TEXT_SUBDUED),
    );
    let mut changed = false;
    for (path, label) in openember_graph::shape_keys::SHAPE {
        if let Some(field) = openember_graph::shape_keys::field(shape, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

/// The keyed rows for the first collider in the document.
pub fn collider_panel(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    graph: &mut openember_graph::Graph,
) -> bool {
    let Some((id, _)) = crate::collider_gizmo::shapes(graph).into_iter().next() else {
        return false;
    };
    let Some(node) = graph.node_mut(id) else {
        return false;
    };
    let openember_graph::NodeKind::Collider(collider) = &mut node.kind else {
        return false;
    };
    ui.separator();
    ui.label(
        RichText::new("Collider keys")
            .size(theme::FONT_LABEL)
            .strong()
            .color(theme::TEXT_SUBDUED),
    );
    let mut changed = false;
    for (path, label) in COLLIDER {
        if let Some(field) = collider_field(collider, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

pub(crate) fn row(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    path: &str,
    label: &str,
    field: &mut f32,
) -> bool {
    let keyed = !timeline.keys_of(path).is_empty();
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(theme::FONT_SMALL)
                .color(theme::TEXT_SUBDUED),
        );
        let shown = timeline.value(path, frame as f32).unwrap_or(*field);
        if keyed {
            let mut shown = shown;
            ui.add_enabled(false, egui::DragValue::new(&mut shown).speed(0.01));
        } else {
            ui.add(egui::DragValue::new(field).speed(0.01));
        }
        let here = timeline.has_key_at(path, frame);
        let glyph = if here { "◆" } else { "◇" };
        let button = ui
            .add(egui::Button::new(RichText::new(glyph).size(12.0)).frame(false))
            .on_hover_text(if here {
                "remove the key on this frame"
            } else {
                "key this value on this frame"
            });
        if button.clicked() {
            if here {
                timeline.remove_key(path, frame);
            } else {
                timeline.set_key(path, frame, shown);
            }
            changed = true;
        }
    });
    changed
}

/// The Force fields a curve can drive, by path.
pub fn force_field<'a>(force: &'a mut ForceParams, path: &str) -> Option<&'a mut f32> {
    Some(match path {
        "force.strength" => &mut force.strength,
        "force.size.0" => &mut force.size[0],
        "force.size.1" => &mut force.size[1],
        "force.size.2" => &mut force.size[2],
        "force.falloff" => &mut force.falloff,
        _ => return None,
    })
}

/// Force paths the inspector can key.
pub const FORCE: [(&str, &str); 5] = [
    ("force.strength", "Force strength"),
    ("force.size.0", "Force size x"),
    ("force.size.1", "Force size y"),
    ("force.size.2", "Force size z"),
    ("force.falloff", "Force falloff"),
];

/// Writes every keyed force value into the document. True when one changed.
pub fn apply_force_keys(timeline: &Timeline, frame: u32, graph: &mut Graph) -> bool {
    let at = frame as f32;
    let mut touched = false;
    let ids: Vec<_> = graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Force(_)))
        .map(|node| node.id)
        .collect();
    for id in ids {
        let Some(node) = graph.node_mut(id) else {
            continue;
        };
        let NodeKind::Force(force) = &mut node.kind else {
            continue;
        };
        for (path, _) in FORCE {
            if let Some(value) = timeline.value(path, at)
                && let Some(field) = force_field(force, path)
                && *field != value
            {
                *field = value;
                touched = true;
            }
        }
    }
    touched
}

/// The keyed rows for one Force node. True when a key was added or removed.
pub fn force_key_rows(
    ui: &mut Ui,
    timeline: &mut Timeline,
    frame: u32,
    force: &mut ForceParams,
) -> bool {
    let mut changed = false;
    for (path, label) in FORCE {
        if let Some(field) = force_field(force, path) {
            changed |= row(ui, timeline, frame, path, label, field);
        }
    }
    changed
}

#[cfg(test)]
mod force_key_tests {
    use super::*;
    use openember_graph::presets;

    fn wind_document() -> openember_graph::Document {
        presets::graph_preset("wind_bent_flame").expect("the wind preset")
    }

    fn strength_at(document: &mut openember_graph::Document, frame: u32) -> f32 {
        apply_force_keys(&document.timeline, frame, &mut document.graph);
        let compiled = document.compile().expect("compile");
        compiled
            .forces
            .first()
            .map(|force| force.strength)
            .unwrap_or(0.0)
    }

    #[test]
    fn a_keyed_force_strength_changes_the_frame() {
        let mut document = wind_document();
        document.timeline.set_key("force.strength", 0, 0.0);
        document.timeline.set_key("force.strength", 20, 6.0);
        let first = strength_at(&mut document, 0);
        let later = strength_at(&mut document, 20);
        assert!((first - 0.0).abs() < 1e-6, "frame 0 strength {first}");
        assert!((later - 6.0).abs() < 1e-6, "frame 20 strength {later}");
        assert!((later - first).abs() > 1.0);
    }

    #[test]
    fn a_force_kind_without_keys_keeps_its_own_value() {
        let mut document = wind_document();
        let before = strength_at(&mut document, 5);
        assert!(before > 0.0, "the preset carries its own strength");
        assert!(!apply_force_keys(
            &document.timeline,
            5,
            &mut document.graph
        ));
    }
}
