//! Pointer and key handling for the canvas.

use egui::{Key, PointerButton, Rect, Response, Ui};
use openember_graph::{Document, NodeId, PinKind};

use crate::graph_canvas::layout::{self, PORT_SLOP, ZOOM_MAX, ZOOM_MIN};
use crate::graph_canvas::{Canvas, Drag, hit, keys, menu};

/// Handles one frame of input.
pub fn frame(
    canvas: &mut Canvas,
    ui: &mut Ui,
    rect: Rect,
    document: &mut Document,
    response: &Response,
) {
    keys::keys(canvas, ui, rect, document);
    zoom(canvas, ui, rect, response);
    pointer(canvas, ui, rect, document, response);
    if let Some(point) = canvas.pointer_screen {
        canvas.hovered_link =
            crate::graph_canvas::links::link_at(&document.graph, canvas.view, rect, point);
    }
    if let Some(point) = canvas.pointer {
        canvas.hovered_link = canvas.hovered_link.or_else(|| {
            crate::graph_canvas::links::link_at(
                &document.graph,
                canvas.view,
                rect,
                canvas.pointer_screen.unwrap_or(point),
            )
        });
    }
}

fn zoom(canvas: &mut Canvas, ui: &Ui, rect: Rect, response: &Response) {
    if !response.hovered() || canvas.drag != Drag::None {
        return;
    }
    let scroll = ui.input(|input| input.smooth_scroll_delta.y);
    if scroll == 0.0 {
        return;
    }
    let before = canvas.view.zoom;
    canvas.view.zoom = (before * (-scroll * 0.0015).exp()).clamp(ZOOM_MIN, ZOOM_MAX);
    if let Some(point) = response.hover_pos() {
        // Keep the graph point under the cursor in place.
        let anchor = canvas.view.graph(rect, point);
        canvas.view.offset = point - rect.min - anchor.to_vec2() * canvas.view.zoom;
    }
}

fn pointer(
    canvas: &mut Canvas,
    ui: &mut Ui,
    rect: Rect,
    document: &mut Document,
    response: &Response,
) {
    let Some(screen) = response.hover_pos() else {
        if response.drag_stopped() {
            canvas.drag = Drag::None;
        }
        return;
    };
    let graph = canvas.view.graph(rect, screen);
    let space = ui.input(|input| input.key_down(Key::Space));
    let middle = ui.input(|input| input.pointer.middle_down());
    let slop = PORT_SLOP;

    if response.drag_started_by(PointerButton::Middle) || (response.drag_started() && space) {
        canvas.drag = Drag::Pan { last: screen };
        return;
    }
    if let Drag::Pan { last } = canvas.drag {
        if response.dragged() {
            canvas.view.offset += screen - last;
            canvas.drag = Drag::Pan { last: screen };
        }
        if response.drag_stopped() {
            canvas.drag = Drag::None;
        }
        return;
    }
    let _ = middle;

    let shift = ui.input(|input| input.modifiers.shift);
    if response.drag_started_by(PointerButton::Primary) || response.clicked() {
        press(canvas, document, graph, screen, slop, response, shift);
    }
    if response.dragged() {
        drag(canvas, document, graph, slop);
    }
    if response.drag_stopped() {
        release(canvas, document, graph, slop);
    }
    if response.secondary_clicked() {
        menu::open_menu(canvas, graph, screen, document);
    }
}

fn press(
    canvas: &mut Canvas,
    document: &mut Document,
    graph: egui::Pos2,
    _screen: egui::Pos2,
    slop: f32,
    _response: &Response,
    shift: bool,
) {
    if let Some((pin, is_output)) = layout::port_at(document.graph.nodes(), graph, slop) {
        if is_output {
            canvas.drag = Drag::Link {
                from: pin,
                kind: pin.pin.kind,
            };
        }
        return;
    }
    if let Some(id) = layout::node_at(document.graph.nodes(), graph) {
        if shift {
            if let Some(index) = canvas.selection.iter().position(|other| *other == id) {
                canvas.selection.remove(index);
            } else {
                canvas.selection.push(id);
            }
            canvas.selected_link = None;
            canvas.status = format!("selected {}", canvas.selection.len());
        } else if !canvas.selection.contains(&id) {
            canvas.selection = vec![id];
            canvas.selected_link = None;
        }
        canvas.snapshot(document);
        canvas.drag = Drag::Nodes { last: graph };
        return;
    }
    canvas.selection.clear();
    canvas.selected_link = None;
    canvas.drag = Drag::Box { origin: graph };
}

fn drag(canvas: &mut Canvas, document: &mut Document, graph: egui::Pos2, _slop: f32) {
    if let Drag::Nodes { last } = canvas.drag {
        let delta = layout::snap(graph) - layout::snap(last);
        if delta != egui::Vec2::ZERO {
            for id in canvas.selection.clone() {
                if let Some(node) = document.graph.node(id) {
                    let at = node.position.unwrap_or([0.0, 0.0]);
                    let next = [at[0] + delta.x, at[1] + delta.y];
                    document.graph.set_position(id, next);
                }
            }
            canvas.drag = Drag::Nodes { last: graph };
            canvas.edited = true;
        }
    }
}

fn release(canvas: &mut Canvas, document: &mut Document, graph: egui::Pos2, slop: f32) {
    match canvas.drag {
        Drag::Link { from, .. } => {
            if let Some(to) = hit::link_target_at(&document.graph, graph, slop, from) {
                canvas.snapshot(document);
                match document.graph.add_link(from, to) {
                    Ok(()) => {
                        canvas.status.clear();
                        canvas.edited = true;
                    }
                    Err(error) => canvas.status = hit::refusal(&error),
                }
            } else if let Some((pin, false)) = layout::port_at(document.graph.nodes(), graph, slop)
            {
                canvas.status = format!(
                    "refused: {} takes {}, not {}",
                    pin.node,
                    document
                        .graph
                        .node(pin.node)
                        .map(|node| describe(node.kind.inputs()))
                        .unwrap_or_default(),
                    from.pin.kind.label()
                );
            }
            canvas.drag = Drag::None;
        }
        Drag::Box { origin } => {
            let screen_origin = origin;
            let current = graph;
            let box_rect = Rect::from_two_pos(screen_origin, current);
            let picked: Vec<NodeId> = document
                .graph
                .nodes()
                .iter()
                .filter(|node| layout::card(node).rect.intersects(box_rect))
                .map(|node| node.id)
                .collect();
            if !picked.is_empty() {
                canvas.selection = picked;
                canvas.status = format!("selected {}", canvas.selection.len());
            }
            canvas.drag = Drag::None;
        }
        _ => canvas.drag = Drag::None,
    }
}

fn describe(kinds: &[PinKind]) -> String {
    if kinds.is_empty() {
        return "no input".to_string();
    }
    kinds
        .iter()
        .map(|kind| kind.label())
        .collect::<Vec<_>>()
        .join(", ")
}
