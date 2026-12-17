//! The look of the finished volume: ramp option presets and the `look_fire`
//! preset.

use crate::params::{LightParams, RenderParams};
use crate::{Document, NodeKind};

use super::box_jet_document;

/// Render settings for one artist ramp option: `fire`, `smoke` or `ember`.
/// The default of every shipped scene preset is the blackbody ramp; these
/// three stay available as explicit ramp choices.
///
/// These are settings only, not documents: an app can drop them onto any
/// Render node.
pub fn look_preset(name: &str) -> Option<RenderParams> {
    let (ramp, exposure, emission, ramp_position, background_top) = match name {
        "fire" => ("fire", 2.2, 0.8, 1.2, [0.06, 0.03, 0.02]),
        "smoke" => ("smoke", 1.8, 0.0, 2.4, [0.04, 0.05, 0.07]),
        "ember" => ("ember", 2.6, 1.1, 0.9, [0.10, 0.04, 0.02]),
        _ => return None,
    };
    Some(RenderParams {
        ramp: ramp.to_string(),
        exposure,
        emission_strength: emission,
        blackbody_ramp_position: ramp_position,
        tonemap: "aces".to_string(),
        gamma: 2.2,
        bloom_strength: 0.25,
        bloom_threshold: 1.2,
        background: "gradient".to_string(),
        background_top,
        background_bottom: [0.02, 0.02, 0.03],
        ..RenderParams::default()
    })
}

/// The names of the look presets, in menu order.
pub const LOOK_PRESET_NAMES: [&str; 3] = ["fire", "smoke", "ember"];

/// The same document as `look_fire`, with `grade: "legacy"` on the Render
/// node, so the viewport draws the old look.
pub fn look_fire_legacy_document() -> Document {
    let mut document = look_fire_document();
    document.name = "look_fire_legacy".to_string();
    let render_id = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id);
    if let Some(NodeKind::Render(params)) = render_id
        .and_then(|id| document.graph.node_mut(id))
        .map(|node| &mut node.kind)
    {
        params.grade = "legacy".to_string();
    }
    document
}

/// The box jet with a warm light inside it and the `fire` look.
pub fn look_fire_document() -> Document {
    let mut document = box_jet_document();
    document.name = "look_fire".to_string();
    let look = RenderParams {
        ramp: "blackbody".to_string(),
        tonemap: "aces".to_string(),
        emission_strength: 0.15,
        exposure: 1.25,
        bloom_strength: 0.22,
        bloom_threshold: 1.25,
        rim_ratio: 0.25,
        background: "gradient".to_string(),
        background_top: [0.10, 0.13, 0.17],
        background_bottom: [0.03, 0.04, 0.055],
        camera_radius: 3.9,
        camera_target: [0.0, -0.18, 0.0],
        lights: vec![LightParams {
            position: [0.0, -0.4, 0.0],
            radius: 0.8,
            color: [1.0, 0.6, 0.25],
            strength: 2.5,
        }],
        ..RenderParams::default()
    };
    let render_id = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id);
    if let Some(node) = render_id.and_then(|id| document.graph.node_mut(id)) {
        node.kind = NodeKind::Render(look);
    }
    // A taller, thinner flame than the box jet, so the look has its own shape.
    let ids: Vec<(crate::NodeId, bool)> = document
        .graph
        .nodes()
        .iter()
        .map(|node| {
            let shape = matches!(node.kind, NodeKind::Shape(_));
            (node.id, shape)
        })
        .collect();
    for (id, is_shape) in ids {
        if let Some(node) = document.graph.node_mut(id) {
            if is_shape {
                node.kind = NodeKind::Shape(
                    crate::params::ShapeParams::sphere(0.22, [0.0, -0.82, 0.0])
                        .with_falloff(crate::params::Falloff::radial(0.10))
                        .with_noise(0.15, 20.0, 23),
                );
            } else if let NodeKind::Emitter(params) = &mut node.kind {
                // A slower push keeps the billowing top inside the box at
                // frame 45, so the plume ends in rolling tongues and not a
                // flat cut on the top of the domain.
                params.velocity = [0.0, 1.5, 0.0];
                params.velocity_rate = 1.0;
                params.fuel = 3.0;
                params.temperature = 3.0;
            } else if let NodeKind::Simulation(params) = &mut node.kind {
                // Gentle rise with strong vorticity and turbulence so the
                // plume rolls and folds instead of standing as a column.
                params.buoyancy = 1.4;
                params.vorticity_confinement = 3.0;
                params.turbulence = 2.2;
            }
        }
    }
    document
}
