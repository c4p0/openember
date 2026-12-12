//! Where the nodes sit on the canvas, and the layout older files get.

use crate::{Graph, NodeId};

/// Distance between two columns, in graph units.
pub const COLUMN: f32 = 250.0;
/// Distance between two rows, in graph units.
pub const ROW: f32 = 150.0;

/// Gives every node without a position a place in a left-to-right layout.
///
/// The column is the longest path from a node with no input, so links run
/// forward. Nodes already placed keep their spot.
pub fn auto_layout(graph: &mut Graph) {
    let placed: Vec<(NodeId, usize)> = graph
        .nodes()
        .iter()
        .map(|node| (node.id, depth(graph, node.id)))
        .collect();
    let mut next_row = [0usize; 16];
    for (id, column) in placed {
        let slot = column.min(next_row.len() - 1);
        let row = next_row[slot];
        next_row[slot] += 1;
        let position = [column as f32 * COLUMN, row as f32 * ROW];
        if graph.node(id).is_some_and(|node| node.position.is_none()) {
            graph.set_position(id, position);
        }
    }
}

/// Like [`auto_layout`] but every node is placed again.
pub fn layout_all(graph: &mut Graph) {
    let ids: Vec<NodeId> = graph.nodes().iter().map(|node| node.id).collect();
    for id in ids {
        if let Some(node) = graph.node_mut(id) {
            node.position = None;
        }
    }
    auto_layout(graph);
}

/// Longest chain of links that ends at `id`.
fn depth(graph: &Graph, id: NodeId) -> usize {
    graph
        .links()
        .iter()
        .filter(|link| link.to.node == id)
        .map(|link| depth(graph, link.from.node) + 1)
        .max()
        .unwrap_or(0)
        .min(15)
}
