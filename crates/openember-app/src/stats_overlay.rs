//! The frame statistics chip in the viewport corner, on with F1.

use egui::{Area, Order, Rect, RichText, Stroke};
use openember_ui::theme;

use crate::stats::{Adaptive, QualityMode, Stats, TOP_NOTCH};

/// What the overlay needs beyond the figures themselves.
#[derive(Clone, Copy)]
pub struct Scene {
    /// Cells along one axis now.
    pub grid: u32,
    /// Cells the artist picked.
    pub picked: u32,
    /// Sprites drawn on the last frame.
    pub particles: usize,
    /// Bytes the solver's fields take.
    pub gpu_bytes: u64,
    /// How many slabs the grid was cut into.
    pub slabs: u32,
    /// The bytes one slab may hold.
    pub slab_bytes: u64,
}

/// The adaptive line, empty when nothing was lowered and no mode is on.
///
/// A lowered setting always says so, and names the grid the artist picked.
pub fn note(adaptive: &Adaptive, grid: u32, picked: u32) -> String {
    if adaptive.lowered() {
        format!(
            "Adaptive {}: quality {}/{}  grid {}³ (picked {}³)",
            adaptive.mode().label(),
            adaptive.notch(),
            TOP_NOTCH,
            grid,
            picked
        )
    } else if adaptive.mode() != QualityMode::Off {
        format!(
            "Adaptive {}: quality {}/{}",
            adaptive.mode().label(),
            TOP_NOTCH,
            TOP_NOTCH
        )
    } else {
        String::new()
    }
}

/// The rows the chip shows.
pub fn lines(stats: &Stats, adaptive: &Adaptive, scene: Scene) -> Vec<String> {
    let mut rows = stats.lines(
        scene.grid,
        scene.particles,
        scene.gpu_bytes,
        &note(adaptive, scene.grid, scene.picked),
    );
    if scene.slabs > 1 {
        rows.push(format!(
            "Grid in {} slabs of {} MB",
            scene.slabs,
            scene.slab_bytes / (1024 * 1024)
        ));
    }
    rows
}

/// Draws the rows as a chip in the corner of the viewport.
pub fn chip(ui: &mut egui::Ui, viewport: Rect, lines: &[String]) {
    let area = Area::new(egui::Id::unique("openember_stats"))
        .order(Order::Foreground)
        .fixed_pos(viewport.min + egui::vec2(8.0, viewport.height() - 150.0))
        .constrain_to(viewport);
    area.show(ui.ctx(), |ui| {
        egui::Frame::new()
            .fill(theme::overlay())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(theme::RADIUS_PANEL)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    for (index, line) in lines.iter().enumerate() {
                        let colour = if index == 0 {
                            theme::text()
                        } else {
                            theme::muted()
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(line).size(theme::FONT_SMALL).color(colour),
                            )
                            .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    }
                });
            });
    });
}
