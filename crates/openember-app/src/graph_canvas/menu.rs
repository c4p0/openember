//! The searchable add-node menu that opens on a right click.

use egui::{Area, Order, Pos2, Rect, Ui};
use openember_graph::{Document, NodeKind};
use openember_ui::theme;

use crate::graph_canvas::{Canvas, hit, layout};

/// An open add-node menu.
#[derive(Clone, Debug, PartialEq)]
pub struct AddMenu {
    /// Where the node will land, in graph space.
    pub at: Pos2,
    /// Where the menu opens, in screen space.
    pub screen: Pos2,
    /// What has been typed so far.
    pub query: String,
}

impl AddMenu {
    /// A menu that adds a node at a graph point, drawn at a screen point.
    pub fn new(at: Pos2, screen: Pos2) -> Self {
        Self {
            at,
            screen,
            query: String::new(),
        }
    }

    /// Types that match the query, case-insensitive.
    pub fn matches(&self) -> Vec<NodeKind> {
        let query = self.query.trim().to_lowercase();
        NodeKind::catalogue()
            .into_iter()
            .filter(|kind| query.is_empty() || kind.label().to_lowercase().contains(&query))
            .collect()
    }
}

/// Draws the menu. Returns the menu when it stays open.
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    menu: Option<AddMenu>,
    document: &mut Document,
    canvas: &mut Canvas,
) -> Option<AddMenu> {
    let mut menu = menu?;
    let mut close = false;
    let mut chosen = None;
    let area = Area::new(egui::Id::unique("openember_add_node"))
        .order(Order::Foreground)
        .fixed_pos(menu.screen.min(rect.max - egui::vec2(220.0, 40.0)))
        .constrain_to(rect);
    area.show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style())
            .fill(theme::LAYER_1)
            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(theme::RADIUS_PANEL)
            .show(ui, |ui| {
                ui.set_min_width(200.0);
                ui.label(
                    egui::RichText::new("Add node")
                        .size(theme::FONT_LABEL)
                        .strong()
                        .color(theme::TEXT_SUBDUED),
                );
                let field = ui.add(
                    egui::TextEdit::singleline(&mut menu.query)
                        .hint_text("search")
                        .desired_width(180.0),
                );
                field.request_focus();
                ui.separator();
                for kind in menu.matches() {
                    if ui.button(kind.label()).clicked() {
                        chosen = Some(kind);
                    }
                }
            });
    });
    if let Some(kind) = chosen {
        add_node_at(canvas, document, kind, menu.at);
        close = true;
    }
    if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    if close { None } else { Some(menu) }
}

/// Opens the add menu at a graph point.
pub fn open_menu(
    canvas: &mut Canvas,
    graph: egui::Pos2,
    screen: egui::Pos2,
    document: &mut Document,
) {
    if layout::node_at(document.graph.nodes(), graph).is_some() {
        return;
    }
    canvas.menu = Some(crate::graph_canvas::menu::AddMenu::new(graph, screen));
}

/// Small helper so the canvas can add a node at the cursor.
/// Adds a node at a graph point, as one undo step.
pub fn add_node_at(
    canvas: &mut Canvas,
    document: &mut Document,
    kind: openember_graph::NodeKind,
    at: egui::Pos2,
) {
    canvas.snapshot(document);
    match document.graph.add_node(kind) {
        Ok(id) => {
            document.graph.set_position(id, [at.x, at.y]);
            canvas.selection = vec![id];
            canvas.edited = true;
            canvas.status = format!("added {id}");
        }
        Err(error) => canvas.status = hit::refusal(&error),
    }
}
