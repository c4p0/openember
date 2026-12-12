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
        .filter_map(|id| match &graph.node(id)?.kind {
            NodeKind::Collider(params) => Some(params.clone()),
            _ => None,
        })
        .collect()
}
