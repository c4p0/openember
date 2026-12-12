//! The view buttons and the auto-orbit toggle in the viewport corner.

use egui::{Area, Order, Rect, RichText, Stroke, Ui};
use openember_ui::theme;

use crate::camera::ViewButton;

/// What the camera bar asked for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraAsk {
    /// A view button was pressed.
    pub view: Option<ViewButton>,
    /// The preview orbit was switched on or off.
    pub orbit: Option<bool>,
}

/// Draws the row of view buttons under the pass bar, at the viewport's
/// top-left, and the auto-orbit toggle beside it.
pub fn bar(ui: &mut Ui, viewport: Rect, orbit_on: bool) -> CameraAsk {
    let mut ask = CameraAsk::default();
    let area = Area::new(egui::Id::unique("openember_camera_bar"))
        .order(Order::Middle)
        .fixed_pos(viewport.min + egui::vec2(8.0, 34.0))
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
                    for button in ViewButton::ALL {
                        let label = RichText::new(button.label())
                            .size(theme::FONT_SMALL)
                            .color(theme::TEXT_SUBDUED);
                        if ui.add(egui::Button::new(label).frame(false)).clicked() {
                            ask.view = Some(button);
                        }
                    }
                    ui.separator();
                    let label = RichText::new("Orbit")
                        .size(theme::FONT_SMALL)
                        .color(if orbit_on {
                            theme::ACCENT
                        } else {
                            theme::TEXT_SUBDUED
                        });
                    if ui
                        .selectable_label(orbit_on, label)
                        .on_hover_text("circles the volume while it plays")
                        .clicked()
                    {
                        ask.orbit = Some(!orbit_on);
                    }
                });
            });
    });
    ask
}
