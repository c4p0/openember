//! Collects the volume masks linked to a Simulation node, chains included.

use crate::masks::CompiledMask;
use crate::pin::{Pin, PinKind};
use crate::{Graph, NodeId, NodeKind, PinRef};

use super::linked_shape;

/// Every mask reachable from the Simulation input, upstream masks first.
pub fn collect_masks(graph: &Graph, sim: NodeId) -> Vec<CompiledMask> {
    masks_into(graph, sim)
}

/// Every mask linked to any node's mask input, upstream masks first.
pub(super) fn masks_into(graph: &Graph, node: NodeId) -> Vec<CompiledMask> {
    let input = PinRef::new(node, Pin::input(PinKind::Mask));
    let mut roots: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    roots.sort_unstable();
    roots.dedup();
    let mut found: Vec<(NodeId, CompiledMask)> = Vec::new();
    for root in roots {
        walk(graph, root, &mut found);
    }
    found.into_iter().map(|(_, mask)| mask).collect()
}

/// Adds one mask after its parents and returns its index in `found`.
fn walk(graph: &Graph, id: NodeId, found: &mut Vec<(NodeId, CompiledMask)>) -> Option<usize> {
    if let Some(index) = found.iter().position(|(node, _)| *node == id) {
        return Some(index);
    }
    let node = graph.node(id)?;
    let NodeKind::VolumeMask(params) = &node.kind else {
        return None;
    };
    let input = PinRef::new(id, Pin::input(PinKind::Mask));
    let mut parents: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    parents.sort_unstable();
    parents.dedup();
    let upstream = parents
        .into_iter()
        .find_map(|parent| walk(graph, parent, found));
    let mask = CompiledMask {
        channel: params.channel,
        shape: linked_shape(graph, id).unwrap_or_else(|| params.shape.clone()),
        strength: params.strength,
        invert: params.invert,
        upstream,
    };
    found.push((id, mask));
    Some(found.len() - 1)
}
