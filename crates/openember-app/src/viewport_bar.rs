//! The pass selector over the viewport and the pass name in its corner.

use egui::{Align2, Area, FontId, Order, Rect, RichText, Stroke, Ui, pos2};
use openember_render::Pass;
use openember_ui::theme;

/// A row of labelled pass buttons at the top of the viewport.
///
/// Returns true on the frame the user picks another pass.
pub fn bar(ui: &mut Ui, viewport: Rect, pass: &mut Pass) -> bool {
    let mut chosen = None;
    let area = Area::new(egui::Id::unique("openember_pass_bar"))
        .order(Order::Middle)
        .fixed_pos(viewport.min + egui::vec2(8.0, 6.0))
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::OVERLAY)
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for option in Pass::ALL {
                        let active = *pass == option;
                        let label = RichText::new(option.label()).size(theme::FONT_SMALL).color(
                            if active {
                                theme::TEXT
                            } else {
                                theme::TEXT_SUBDUED
                            },
                        );
                        let button = ui.selectable_label(active, label);
                        let button = if option == Pass::Pressure {
                            button.on_hover_text("pressure field of the projection solve")
                        } else {
                            button
                        };
                        if button.clicked() {
                            chosen = Some(option);
                        }
                    }
                });
            });
    });
    match chosen {
        Some(option) if option != *pass => {
            *pass = option;
            true
        }
        _ => false,
    }
}

/// The pass name in the top right corner, plus a note under it.
pub fn corner(ui: &Ui, viewport: Rect, pass: Pass, note: &str) {
    let painter = ui.painter_at(viewport);
    let at = pos2(viewport.max.x - 12.0, viewport.min.y + 14.0);
    painter.text(
        at,
        Align2::RIGHT_TOP,
        pass.label(),
        FontId::proportional(13.0),
        theme::TEXT,
    );
    let sub = match pass {
        Pass::Beauty => "graded look",
        Pass::Density => "density, no lighting",
        Pass::Temperature => "temperature, fire ramp",
        Pass::Velocity => "velocity direction as RGB",
        Pass::Pressure => "solver pressure",
        Pass::Matte => "white on transparent",
        Pass::Depth => "depth between the box planes",
        Pass::Isosurface => "density surface, gradient shading",
        Pass::Shaded => "graded look, stronger light",
    };
    painter.text(
        at + egui::vec2(0.0, 18.0),
        Align2::RIGHT_TOP,
        sub,
        FontId::proportional(11.0),
        theme::TEXT_SUBDUED,
    );
    if !note.is_empty() {
        painter.text(
            pos2(viewport.min.x + 12.0, viewport.max.y - 10.0),
            Align2::LEFT_BOTTOM,
            note,
            FontId::proportional(11.0),
            theme::TEXT_SUBDUED,
        );
    }
}

/// The pass asked for by `OPENEMBER_PASS`, for a headless capture.
pub fn from_env() -> Option<Pass> {
    std::env::var("OPENEMBER_PASS")
        .ok()
        .and_then(|name| Pass::from_name(&name))
}

/// A Library button at the top right of the viewport, under the pass name.
pub fn library_button(ui: &mut Ui, viewport: Rect) -> bool {
    let mut clicked = false;
    let area = Area::new(egui::Id::unique("openember_library_button"))
        .order(Order::Middle)
        .fixed_pos(egui::pos2(viewport.max.x - 78.0, viewport.min.y + 56.0))
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::OVERLAY)
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                if ui
                    .button(RichText::new("Library").size(theme::FONT_SMALL))
                    .clicked()
                {
                    clicked = true;
                }
            });
    });
    clicked
}
