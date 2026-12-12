//! Link hit-tests: which port under the cursor would take the drag.

use egui::Rect;
use openember_graph::{Document, Pin, PinRef};

use crate::graph_canvas::layout;
use crate::graph_canvas::{Canvas, Drag};

/// The input port under the pointer that would accept the drag.
pub fn link_target_at(
    data: &openember_graph::Graph,
    graph: egui::Pos2,
    slop: f32,
    from: PinRef,
) -> Option<PinRef> {
    let (pin, is_output) = layout::port_at(data.nodes(), graph, slop)?;
    if is_output {
        return None;
    }
    let node = data.node(pin.node)?;
    if !layout::accepts_input(&node.kind, from.pin.kind) {
        return None;
    }
    if pin.node == from.node {
        return None;
    }
    // A link from the drag source into this port must not close a loop.
    if data.would_cycle(from.node, pin.node) {
        return None;
    }
    Some(PinRef::new(pin.node, Pin::input(from.pin.kind)))
}

/// The valid target under the pointer for an open link drag.
pub fn link_target(canvas: &Canvas, document: &Document, _rect: Rect) -> Option<PinRef> {
    let Drag::Link { from, .. } = canvas.drag else {
        return None;
    };
    let point = canvas.pointer?;
    link_target_at(&document.graph, point, 5.0, from)
}

pub fn refusal(error: &openember_graph::GraphError) -> String {
    let text = error.to_string();
    format!("refused: {text}")
}
