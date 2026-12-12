//! Keys: fit, delete, undo, redo, select all and escape.

use egui::{Key, Rect, Ui};
use openember_graph::Document;

use crate::graph_canvas::Canvas;

pub fn keys(canvas: &mut Canvas, ui: &mut Ui, rect: Rect, document: &mut Document) {
    let (ctrl, shift) = ui.input(|input| {
        (
            input.modifiers.ctrl || input.modifiers.command,
            input.modifiers.shift,
        )
    });
    let fits = ui.input(|input| input.key_pressed(Key::F));
    let deletes =
        ui.input(|input| input.key_pressed(Key::Delete) || input.key_pressed(Key::Backspace));
    let escape = ui.input(|input| input.key_pressed(Key::Escape));
    let all = ui.input(|input| input.key_pressed(Key::A) && ctrl);
    let undo = ui.input(|input| input.key_pressed(Key::Z) && ctrl && !shift);
    let redo = ui.input(|input| input.key_pressed(Key::Z) && ctrl && shift);
    if undo {
        canvas.status = if canvas.undo(document) {
            "undo".into()
        } else {
            "nothing to undo".into()
        };
        return;
    }
    if redo {
        canvas.status = if canvas.redo(document) {
            "redo".into()
        } else {
            "nothing to redo".into()
        };
        return;
    }
    if fits {
        canvas.fit(rect, &document.graph);
        canvas.status = "fit".into();
    }
    if all {
        canvas.selection = document.graph.nodes().iter().map(|node| node.id).collect();
        canvas.selected_link = None;
        canvas.status = "selected all".into();
    }
    if escape {
        canvas.selection.clear();
        canvas.selected_link = None;
        canvas.menu = None;
        canvas.status.clear();
    }
    if deletes {
        delete_selection(canvas, document);
    }
}

/// Removes the selected nodes and link.
pub fn delete_selection(canvas: &mut Canvas, document: &mut Document) {
    if canvas.selection.is_empty() && canvas.selected_link.is_none() {
        return;
    }
    canvas.snapshot(document);
    let mut removed = 0;
    for id in canvas.selection.clone() {
        if document.graph.remove_node(id) {
            removed += 1;
        }
    }
    if let Some(link) = canvas.selected_link.take()
        && document.graph.remove_link(link)
    {
        removed += 1;
    }
    canvas.selection.clear();
    canvas.status = format!("deleted {removed} item(s)");
    canvas.edited = true;
}
