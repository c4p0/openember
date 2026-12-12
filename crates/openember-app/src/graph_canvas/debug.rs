//! Heads-up: these hooks only exist so a headless capture can show a canvas
//! state. They are read once at startup and never touch the graph itself.

use egui::Pos2;
use openember_graph::{Document, Pin, PinKind, PinRef};

use crate::graph_canvas::{Canvas, Drag, layout};

/// Applies `OPENEMBER_VIEW` and `OPENEMBER_CANVAS`. True when the graph view
/// should open first.
pub fn apply(canvas: &mut Canvas, document: &mut Document) -> bool {
    if std::env::var("OPENEMBER_VIEW").unwrap_or_default() != "graph" {
        return false;
    }
    if document
        .graph
        .nodes()
        .iter()
        .any(|node| node.position.is_none())
    {
        openember_graph::layout::layout_all(&mut document.graph);
    }
    match std::env::var("OPENEMBER_CANVAS")
        .unwrap_or_default()
        .as_str()
    {
        "drag" => start_drag(canvas, document),
        "select" => select_summary_node(canvas, document),
        _ => {}
    }
    true
}

fn find(document: &Document, kind: &str) -> Option<openember_graph::NodeId> {
    document
        .graph
        .nodes()
        .iter()
        .find(|node| format!("{:?}", node.kind).starts_with(kind))
        .map(|node| node.id)
}

fn port(
    document: &Document,
    id: openember_graph::NodeId,
    input: bool,
    index: usize,
) -> Option<Pos2> {
    let card = layout::card(document.graph.node(id)?);
    let pins = if input { &card.inputs } else { &card.outputs };
    pins.get(index).map(|(_, at)| *at)
}

/// A new collider node, with a link being pulled from it into the simulation.
fn start_drag(canvas: &mut Canvas, document: &mut Document) {
    let Ok(collider) = document
        .graph
        .add_node(openember_graph::NodeKind::Collider(Default::default()))
    else {
        return;
    };
    document.graph.set_position(collider, [180.0, 420.0]);
    let target = find(document, "Simulation").and_then(|sim| port(document, sim, true, 2));
    canvas.drag = Drag::Link {
        from: PinRef::new(collider, Pin::output(PinKind::Collider)),
        kind: PinKind::Collider,
    };
    canvas.debug_cursor = target.map(|at| at + egui::vec2(6.0, 0.0));
    canvas.status = "dragging a collider link onto the simulation".to_string();
}

/// The render node selected, so its links draw in the accent colour.
fn select_summary_node(canvas: &mut Canvas, document: &Document) {
    let Some(node) = find(document, "Emitter") else {
        return;
    };
    canvas.selection = vec![node];
    canvas.selected_link = document
        .graph
        .links()
        .iter()
        .find(|link| link.from.node == node)
        .copied();
    canvas.status = "Delete removes the node and its links".to_string();
}
