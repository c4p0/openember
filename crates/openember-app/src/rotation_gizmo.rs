//! The viewport rotation gizmo: three rings around the volume centre drawn
//! with the shared theme tokens, and ring drags that orbit the camera with the
//! same sensitivity as the left-drag orbit controls.

use egui::{ClippedPrimitive, Pos2, Rect, Shape, Stroke};
use glam::Vec3;
use openember_core::Grid;
use openember_ui::theme;

use crate::collider_gizmo::{frame_camera, project};

/// The three rotation axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Ring about X, tilts the orbit pitch.
    X,
    /// Ring about Y, turns the orbit yaw.
    Y,
    /// Ring about Z, tilts the orbit pitch.
    Z,
}

/// The radius of the rings in view fraction, and the hit tolerance in points.
const HIT_POINTS: f32 = 12.0;
const SEGMENTS: usize = 48;

/// The world centre of the volume.
fn centre(grid: Grid) -> Vec3 {
    let cell = grid.cell_size;
    Vec3::new(
        (grid.size[0] as f32 - 1.0) * 0.5 * cell,
        (grid.size[1] as f32 - 1.0) * 0.5 * cell,
        (grid.size[2] as f32 - 1.0) * 0.5 * cell,
    )
}

/// The world radius of the rings.
fn radius(grid: Grid) -> f32 {
    let extent = grid.cell_size * grid.size[0] as f32;
    (extent * 0.42).max(0.05)
}

fn ring_point(axis: Axis, angle: f32, centre: Vec3, radius: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    match axis {
        Axis::X => centre + Vec3::new(0.0, c * radius, s * radius),
        Axis::Y => centre + Vec3::new(c * radius, 0.0, s * radius),
        Axis::Z => centre + Vec3::new(c * radius, s * radius, 0.0),
    }
}

fn axis_colour(axis: Axis) -> egui::Color32 {
    match axis {
        Axis::X => theme::negative(),
        Axis::Y => theme::notice(),
        Axis::Z => theme::accent(),
    }
}

/// The polylines of the three rings in screen space.
pub fn shapes(grid: Grid, yaw: f32, pitch: f32, zoom: f32, rect: Rect) -> Vec<Shape> {
    if rect.width() < 80.0 || rect.height() < 80.0 {
        return Vec::new();
    }
    let (_, view) = frame_camera(grid, yaw, pitch, zoom);
    let centre = centre(grid);
    let radius = radius(grid);
    let mut out = Vec::new();
    for axis in [Axis::X, Axis::Y, Axis::Z] {
        let stroke = Stroke::new(1.6, axis_colour(axis));
        let mut previous: Option<Pos2> = None;
        for step in 0..=SEGMENTS {
            let angle = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
            let point = ring_point(axis, angle, centre, radius);
            let at = project(point, view, rect);
            if let (Some(a), Some(b)) = (previous, at) {
                out.push(Shape::line_segment([a, b], stroke));
            }
            previous = at;
        }
    }
    out
}

/// The ring under the pointer, if any.
pub fn axis_at(
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
    pointer: Pos2,
) -> Option<Axis> {
    if rect.width() < 80.0 || rect.height() < 80.0 {
        return None;
    }
    let (_, view) = frame_camera(grid, yaw, pitch, zoom);
    let centre = centre(grid);
    let radius = radius(grid);
    let mut best: Option<(f32, Axis)> = None;
    for axis in [Axis::X, Axis::Y, Axis::Z] {
        let mut previous: Option<Pos2> = None;
        for step in 0..=SEGMENTS {
            let angle = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
            let at = project(ring_point(axis, angle, centre, radius), view, rect);
            if let (Some(a), Some(b)) = (previous, at) {
                let distance = distance_to_segment(pointer, a, b);
                if distance <= HIT_POINTS && best.is_none_or(|(d, _)| distance < d) {
                    best = Some((distance, axis));
                }
            }
            previous = at;
        }
    }
    best.map(|(_, axis)| axis)
}

fn distance_to_segment(point: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 <= 1.0e-6 {
        return point.distance(a);
    }
    let t = ((point - a).dot(ab) / len2).clamp(0.0, 1.0);
    point.distance(a + ab * t)
}

/// Applies a ring drag to the camera orbit using the same sensitivity as the
/// left-drag orbit: `-delta.x * 0.006` yaw and `-delta.y * 0.006` pitch,
/// clamped to the existing pitch range.
pub fn drag_orbit(axis: Axis, delta: egui::Vec2, yaw: f32, pitch: f32) -> (f32, f32) {
    let yaw = match axis {
        Axis::Y => yaw - delta.x * 0.006,
        Axis::X | Axis::Z => yaw - delta.x * 0.003,
    };
    let pitch = match axis {
        Axis::X | Axis::Z => (pitch - delta.y * 0.006).clamp(-1.2, 1.2),
        Axis::Y => pitch,
    };
    (yaw, pitch)
}

/// Clipped paint jobs for the viewport overlay.
pub fn jobs(
    ctx: &egui::Context,
    grid: Grid,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    rect: Rect,
) -> Vec<ClippedPrimitive> {
    let shapes = shapes(grid, yaw, pitch, zoom, rect);
    if shapes.is_empty() {
        return Vec::new();
    }
    let clipped: Vec<egui::epaint::ClippedShape> = shapes
        .into_iter()
        .map(|shape| egui::epaint::ClippedShape {
            shape,
            clip_rect: rect,
            transform_after_tessellation: Default::default(),
        })
        .collect();
    ctx.tessellate(clipped, ctx.pixels_per_point())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            size: [64, 64, 64],
            cell_size: 2.0 / 64.0,
        }
    }

    #[test]
    fn rings_project_to_the_viewport_with_three_axes() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(640.0, 360.0));
        let shapes = shapes(grid(), 0.7, 0.35, 1.0, rect);
        assert!(!shapes.is_empty());
        assert!(shapes.len() >= 3 * SEGMENTS);
    }

    #[test]
    fn dragging_a_ring_orbits_like_the_camera() {
        let (yaw, pitch) = drag_orbit(Axis::Y, egui::vec2(10.0, 0.0), 0.7, 0.35);
        assert!((yaw - (0.7 - 0.06)).abs() < 1.0e-5);
        assert!((pitch - 0.35).abs() < 1.0e-5);
        let (_, pitch) = drag_orbit(Axis::X, egui::vec2(0.0, -1000.0), 0.7, 0.35);
        assert!((pitch - 1.2).abs() < 1.0e-5, "pitch clamps like orbit");
    }

    #[test]
    fn pointer_over_a_ring_picks_an_axis() {
        let grid = grid();
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(640.0, 360.0));
        // A ring point at angle 0 on Y is the right edge; project it.
        let (_, view) = frame_camera(grid, 0.7, 0.35, 1.0);
        let point = project(
            ring_point(Axis::Y, 0.0, centre(grid), radius(grid)),
            view,
            rect,
        )
        .expect("inside view");
        assert!(axis_at(grid, 0.7, 0.35, 1.0, rect, point).is_some());
    }
}
