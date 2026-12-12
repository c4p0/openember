//! Collects the colliders linked to a Simulation node.

use crate::params::ColliderParams;
use crate::pin::{Pin, PinKind};
use crate::{Graph, NodeId, NodeKind, PinRef};

/// Every Collider node linked to the Simulation input, by node id.
pub fn collect_colliders(graph: &Graph, sim: NodeId) -> Vec<ColliderParams> {
    let input = PinRef::new(sim, Pin::input(PinKind::Collider));
    let mut ids: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .filter_map(|id| {
            let mut params = match &graph.node(id)?.kind {
                NodeKind::Collider(params) | NodeKind::CylinderCollider(params) => params.clone(),
                _ => return None,
            };
            // A linked Shape replaces the typed geometry, so the collider
            // follows the shape in the graph.
            if let Some(shape) = linked_shape(graph, id) {
                params.shape = shape;
                params.kind = crate::params::ColliderKind::Mesh;
                params.mesh = None;
            }
            Some(params)
        })
        .collect()
}

/// The Shape node linked to a collider's Shape input, when there is one.
fn linked_shape(graph: &Graph, collider: NodeId) -> Option<crate::params::ShapeParams> {
    let input = PinRef::new(collider, Pin::input(PinKind::Shape));
    let links = graph.links_into(input);
    let from = links.first()?.from.node;
    match &graph.node(from)?.kind {
        NodeKind::Shape(shape) => Some(shape.clone()),
        _ => None,
    }
}
