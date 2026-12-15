//! Keyed Mask fields: the timeline paths, the animated mask, and the write
//! back into the graph.
//!
//! These are the same keys as every other animated value, in the same
//! [`crate::Timeline`], so they share the diamonds, the curve kinds and the
//! scene file. A path with no keys leaves the mask's own value alone.

use crate::params::{MaskChannel, MaskShape, VolumeMaskParams};
use crate::{Graph, NodeKind, Timeline};

/// Mask fields the timeline can drive, with their path and panel label.
pub const MASK: [(&str, &str); 6] = [
    ("mask.centre.0", "Position X"),
    ("mask.centre.1", "Position Y"),
    ("mask.centre.2", "Position Z"),
    ("mask.size", "Mask size"),
    ("mask.softness", "Mask distance"),
    ("mask.strength", "Mask intensity"),
];

/// Path of the `Cuts` row. The timeline holds numbers, so the channel is
/// stored as a code: 0 density, 1 heat, 2 both, 3 velocity.
pub const CUTS: &str = "mask.cuts";

/// The field behind a path, or None when the path is not a Mask field.
pub fn field<'a>(mask: &'a mut VolumeMaskParams, path: &str) -> Option<&'a mut f32> {
    let shape = mask.mask_shape();
    Some(match path {
        "mask.centre.0" => &mut mask.shape.position[0],
        "mask.centre.1" => &mut mask.shape.position[1],
        "mask.centre.2" => &mut mask.shape.position[2],
        "mask.size" => match shape {
            MaskShape::Sphere => &mut mask.shape.radius,
            MaskShape::Box => &mut mask.shape.size[0],
        },
        "mask.softness" => &mut mask.shape.falloff.distance,
        "mask.strength" => &mut mask.strength,
        _ => return None,
    })
}

/// True when the timeline drives any Mask field.
pub fn has_keys(timeline: &Timeline) -> bool {
    timeline
        .keys
        .iter()
        .any(|key| key.path.starts_with("mask."))
}

/// The mask with every keyed field read at `frame`.
///
/// `frame` may sit between two whole frames: the value is interpolated, so a
/// moving cut is where the curve says at that moment.
pub fn animated(mask: &VolumeMaskParams, timeline: &Timeline, frame: f32) -> VolumeMaskParams {
    let mut out = mask.clone();
    for (path, _) in MASK {
        if let Some(value) = timeline.value(path, frame)
            && let Some(slot) = field(&mut out, path)
        {
            *slot = value;
        }
    }
    if let Some(code) = timeline.value(CUTS, frame) {
        out.channel = MaskChannel::from_cuts_code(code);
    }
    out.set_softness(out.softness());
    out
}

/// Writes every keyed Mask value into every Mask node. True when one moved.
pub fn apply(graph: &mut Graph, timeline: &Timeline, frame: f32) -> bool {
    if !has_keys(timeline) {
        return false;
    }
    let ids: Vec<_> = graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::VolumeMask(_)))
        .map(|node| node.id)
        .collect();
    let mut touched = false;
    for id in ids {
        let Some(node) = graph.node_mut(id) else {
            continue;
        };
        let NodeKind::VolumeMask(mask) = &mut node.kind else {
            continue;
        };
        for (path, _) in MASK {
            if let Some(value) = timeline.value(path, frame)
                && let Some(slot) = field(mask, path)
                && *slot != value
            {
                *slot = value;
                touched = true;
            }
        }
        if let Some(code) = timeline.value(CUTS, frame) {
            let channel = MaskChannel::from_cuts_code(code);
            if mask.channel != channel {
                mask.channel = channel;
                touched = true;
            }
        }
        // A keyed softness above zero needs the radial falloff switched on.
        mask.set_softness(mask.softness());
    }
    touched
}
