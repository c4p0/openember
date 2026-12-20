//! The start state: the card the viewport shows before a project is opened.
//!
//! It is the first thing a new user sees: a title, a button for the Project
//! manager, a button for a new project and the three newest projects by name.
//! One click, or the close cross, puts it away for the session.

use egui::{Area, Order, Rect, RichText, Stroke};
use openember_library::Recents;
use openember_ui::theme;

use crate::project_manager::Action;

/// Draws the card. True when the user put it away.
pub(crate) fn card(
    ui: &mut egui::Ui,
    viewport: Rect,
    recents: &Recents,
    manager_open: &mut bool,
    dismissed: &mut bool,
) -> Option<Action> {
    let mut action = None;
    let at = egui::pos2(viewport.center().x - 165.0, viewport.top() + 64.0);
    let area = Area::new(egui::Id::unique("openember_start_state"))
        .order(Order::Foreground)
        .fixed_pos(at)
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("OpenEmber").size(theme::FONT_LABEL));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if openember_ui::icons::small_icon_button(
                            ui,
                            "x",
                            12.0,
                            theme::muted(),
                            "put the card away",
                        )
                        .clicked()
                        {
                            *dismissed = true;
                        }
                    });
                });
                ui.label(
                    RichText::new("Live smoke and fire, in a node graph.")
                        .size(theme::FONT_SMALL)
                        .color(theme::muted()),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Project manager").clicked() {
                        *manager_open = true;
                        *dismissed = true;
                    }
                    if ui.button("New project").clicked() {
                        action = Some(Action::NewProject);
                        *dismissed = true;
                    }
                });
                let recent: Vec<&openember_library::RecentItem> =
                    recents.of_kind("project").into_iter().take(3).collect();
                if !recent.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Recent projects")
                            .size(theme::FONT_SMALL)
                            .color(theme::muted()),
                    );
                    for item in recent {
                        if ui
                            .add(egui::Button::new(
                                RichText::new(&item.title).size(theme::FONT_SMALL),
                            ))
                            .clicked()
                        {
                            action = Some(Action::OpenProject(item.path.clone()));
                            *dismissed = true;
                        }
                    }
                }
            });
    });
    action
}
