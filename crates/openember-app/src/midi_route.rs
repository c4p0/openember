//! MIDI channels driving values over the timeline.
//!
//! A routed channel writes `offset + velocity * gain` into one value each
//! frame, so a drum hit pulses the fuel and a note pushes the wind. The value
//! is absolute, the same as a key, and it is written after the keys so the
//! note wins where the two meet.

use openember_core::SimParams;
use openember_graph::{Document, EmitterSource, MidiTarget, NodeKind};

/// Writes every routed MIDI value into the live values for one frame.
pub(crate) fn apply(
    document: &mut Document,
    frame: u32,
    fps: u32,
    sim: &mut SimParams,
    emitters: &mut [EmitterSource],
) -> bool {
    let mut touched = false;
    let nodes: Vec<openember_graph::MidiImportParams> = document
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::MidiImport(params) => Some(params.clone()),
            _ => None,
        })
        .collect();
    for params in &nodes {
        if params.error.is_some() || params.notes.is_empty() {
            continue;
        }
        for route in &params.routes {
            if route.target == MidiTarget::Off {
                continue;
            }
            let velocity = params.file_velocity(route.channel, frame, fps);
            let value = route.offset + velocity * route.gain;
            touched |= write(document, sim, emitters, route.target, value);
        }
    }
    touched
}

/// Writes one value. True when something changed.
fn write(
    document: &mut Document,
    sim: &mut SimParams,
    emitters: &mut [EmitterSource],
    target: MidiTarget,
    value: f32,
) -> bool {
    let value = if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    };
    match target {
        MidiTarget::Off => false,
        MidiTarget::Fuel => {
            for emitter in emitters.iter_mut() {
                emitter.fuel = value;
            }
            !emitters.is_empty()
        }
        MidiTarget::Rate => {
            for emitter in emitters.iter_mut() {
                emitter.sample_density = value;
            }
            !emitters.is_empty()
        }
        MidiTarget::Temperature => {
            for emitter in emitters.iter_mut() {
                emitter.temperature = value;
            }
            !emitters.is_empty()
        }
        MidiTarget::Buoyancy => {
            sim.buoyancy = value;
            true
        }
        MidiTarget::Wind => wind_strength(document, value),
        MidiTarget::BlurRadius | MidiTarget::LightIntensity => match target {
            MidiTarget::BlurRadius => blur_radius(document, value),
            _ => light_intensity(document, value),
        },
    }
}

/// The strength of every Force node in the document.
fn wind_strength(document: &mut Document, value: f32) -> bool {
    let ids: Vec<_> = document
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Force(_)))
        .map(|node| node.id)
        .collect();
    let mut touched = false;
    for id in ids {
        if let Some(node) = document.graph.node_mut(id)
            && let NodeKind::Force(params) = &mut node.kind
            && (params.strength - value).abs() > f32::EPSILON
        {
            params.strength = value;
            touched = true;
        }
    }
    touched
}

/// The blur radius of the first Blur node in the document.
fn blur_radius(document: &mut Document, value: f32) -> bool {
    let ids: Vec<_> = document
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Blur(_)))
        .map(|node| node.id)
        .collect();
    let mut touched = false;
    for id in ids {
        if let Some(node) = document.graph.node_mut(id)
            && let NodeKind::Blur(params) = &mut node.kind
            && (params.radius - value).abs() > f32::EPSILON
        {
            params.radius = value;
            touched = true;
        }
    }
    touched
}

/// The intensity of the first light in the document.
fn light_intensity(document: &mut Document, value: f32) -> bool {
    let ids: Vec<_> = document
        .graph
        .nodes()
        .iter()
        .filter(|node| {
            matches!(
                node.kind,
                NodeKind::PointLight(_) | NodeKind::DirectionalLight(_)
            )
        })
        .map(|node| node.id)
        .collect();
    let mut touched = false;
    for id in ids {
        let Some(node) = document.graph.node_mut(id) else {
            continue;
        };
        let intensity = match &mut node.kind {
            NodeKind::PointLight(params) => Some(&mut params.intensity),
            NodeKind::DirectionalLight(params) => Some(&mut params.intensity),
            _ => None,
        };
        if let Some(field) = intensity
            && (*field - value).abs() > f32::EPSILON
        {
            *field = value;
            touched = true;
        }
    }
    touched
}
