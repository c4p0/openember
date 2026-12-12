//! Small paint helpers: the dot grid, a link curve and the status line.

use egui::epaint::CubicBezierShape;
use egui::{Color32, Painter, Pos2, Rect, Stroke, pos2};

use crate::graph_canvas::layout::{self, View};
use crate::graph_canvas::links;

/// The dot grid, spaced with the zoom and capped so it never turns to mush.
pub fn grid(painter: &Painter, rect: Rect, view: View) {
    let step = layout::GRID * view.zoom;
    if step < 6.0 {
        return;
    }
    let dot = Stroke::new(1.0, openember_ui::theme::BORDER_SUBTLE);
    let start_x = rect.min.x + view.offset.x.rem_euclid(step);
    let start_y = rect.min.y + view.offset.y.rem_euclid(step);
    let mut x = start_x;
    while x < rect.max.x {
        let mut y = start_y;
        while y < rect.max.y {
            painter.circle_filled(pos2(x, y), 1.0, dot.color);
            y += step;
        }
        x += step;
    }
}

/// Draws a link: the plain curve, or one bend when a node is in the way.
pub fn route(painter: &Painter, from: Pos2, to: Pos2, blockers: &[Rect], stroke: Stroke) {
    let points = links::route_points(from, to, blockers);
    if points.len() <= 2 {
        curve(painter, from, to, stroke);
        return;
    }
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
    if let Some(bend) = points.get(1) {
        painter.circle_filled(*bend, stroke.width.max(1.0), stroke.color);
    }
}

pub fn curve(painter: &Painter, from: Pos2, to: Pos2, stroke: Stroke) {
    let controls = links::controls(from, to);
    painter.add(CubicBezierShape::from_points_stroke(
        controls,
        false,
        Color32::TRANSPARENT,
        stroke,
    ));
}
