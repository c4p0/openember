//! Keyed Shape fields: the timeline paths, the animated shape, and the write
//! back into the graph.
//!
//! These are the same keys as every other animated value, in the same
//! [`crate::Timeline`], so they share the diamonds, the curve kinds and the
//! scene file. A path with no keys leaves the shape's own value alone.

use crate::params::ShapeParams;
use crate::{Graph, NodeKind, Timeline};

/// Shape fields the timeline can drive, with their path and panel label.
pub const SHAPE: [(&str, &str); 10] = [
    ("shape.position.0", "Shape x"),
    ("shape.position.1", "Shape y"),
    ("shape.position.2", "Shape z"),
    ("shape.rotation.0", "Shape pitch"),
    ("shape.rotation.1", "Shape yaw"),
    ("shape.rotation.2", "Shape roll"),
    ("shape.scale", "Shape scale"),
    ("shape.density", "Shape density"),
    ("shape.temperature", "Shape temperature"),
    ("shape.velocity", "Shape velocity"),
];

/// The field behind a path, or None when the path is not a Shape field.
pub fn field<'a>(shape: &'a mut ShapeParams, path: &str) -> Option<&'a mut f32> {
    Some(match path {
        "shape.position.0" => &mut shape.position[0],
        "shape.position.1" => &mut shape.position[1],
        "shape.position.2" => &mut shape.position[2],
        "shape.rotation.0" => &mut shape.rotation[0],
        "shape.rotation.1" => &mut shape.rotation[1],
        "shape.rotation.2" => &mut shape.rotation[2],
        "shape.scale" => &mut shape.scale,
        "shape.density" => &mut shape.density,
        "shape.temperature" => &mut shape.temperature,
        "shape.velocity" => &mut shape.emit_velocity,
        _ => return None,
    })
}

/// True when the timeline drives any Shape or Mask field.
pub fn has_keys(timeline: &Timeline) -> bool {
    timeline
        .keys
        .iter()
        .any(|key| key.path.starts_with("shape.") || key.path.starts_with("mask."))
}

/// The shape with every keyed field read at `frame`.
///
/// `frame` may sit between two whole frames: the value is interpolated, so a
/// substep gets the placement of its own moment and not of the frame start.
pub fn animated(shape: &ShapeParams, timeline: &Timeline, frame: f32) -> ShapeParams {
    let mut out = shape.clone();
    for (path, _) in SHAPE {
        if let Some(value) = timeline.value(path, frame)
            && let Some(slot) = field(&mut out, path)
        {
            *slot = value;
        }
    }
    out
}

/// Writes every keyed Shape value into every Shape node. True when one moved.
pub fn apply(graph: &mut Graph, timeline: &Timeline, frame: f32) -> bool {
    if !has_keys(timeline) {
        return false;
    }
    // Masks share this call, so one place moves every keyed cut.
    let mut touched = crate::mask_keys::apply(graph, timeline, frame);
    let ids: Vec<_> = graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Shape(_)))
        .map(|node| node.id)
        .collect();
    for id in ids {
        let Some(node) = graph.node_mut(id) else {
            continue;
        };
        let NodeKind::Shape(shape) = &mut node.kind else {
            continue;
        };
        for (path, _) in SHAPE {
            if let Some(value) = timeline.value(path, frame)
                && let Some(slot) = field(shape, path)
                && *slot != value
            {
                *slot = value;
                touched = true;
            }
        }
    }
    touched
}
