//! Bezier links: the curve, its hit test and the colours.

use egui::{Color32, Pos2, Rect, Stroke, pos2};
use openember_graph::{Graph, Link};
use openember_ui::theme;

use crate::graph_canvas::layout::{self, View};

/// Control points of the curve between two points.
pub fn controls(from: Pos2, to: Pos2) -> [Pos2; 4] {
    let reach = ((to.x - from.x).abs() * 0.5).clamp(40.0, 180.0);
    [
        from,
        pos2(from.x + reach, from.y),
        pos2(to.x - reach, to.y),
        to,
    ]
}

/// One point on the cubic curve.
pub fn point_at(controls: [Pos2; 4], t: f32) -> Pos2 {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    pos2(
        a * controls[0].x + b * controls[1].x + c * controls[2].x + d * controls[3].x,
        a * controls[0].y + b * controls[1].y + c * controls[2].y + d * controls[3].y,
    )
}

/// Distance from a point to the curve, sampled.
#[allow(dead_code)] // kept for wire hit-testing
pub fn distance_to_curve(from: Pos2, to: Pos2, point: Pos2) -> f32 {
    let controls = controls(from, to);
    let mut best = f32::MAX;
    let mut previous = point_at(controls, 0.0);
    for step in 1..=24 {
        let now = point_at(controls, step as f32 / 24.0);
        best = best.min(distance_to_segment(previous, now, point));
        previous = now;
    }
    best
}

fn distance_to_segment(a: Pos2, b: Pos2, p: Pos2) -> f32 {
    let ab = b - a;
    let length = ab.length_sq();
    if length < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / length).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Screen position of a link's two ends.
pub fn ends(graph: &Graph, link: Link, view: View, rect: Rect) -> Option<(Pos2, Pos2)> {
    let from = graph.node(link.from.node)?;
    let to = graph.node(link.to.node)?;
    let start = layout::card(from)
        .outputs
        .iter()
        .find(|(kind, _)| *kind == link.from.pin.kind)
        .map(|(_, at)| *at)?;
    let end = layout::card(to)
        .inputs
        .iter()
        .find(|(kind, _)| *kind == link.to.pin.kind)
        .map(|(_, at)| *at)?;
    Some((view.screen(rect, start), view.screen(rect, end)))
}

/// Screen rectangle of one node card.
pub fn node_rect(
    graph: &Graph,
    id: openember_graph::NodeId,
    view: View,
    rect: Rect,
) -> Option<Rect> {
    let card = layout::card(graph.node(id)?);
    Some(Rect::from_min_max(
        view.screen(rect, card.rect.min),
        view.screen(rect, card.rect.max),
    ))
}

/// The node rectangles a link may not cross: every node but its own two ends.
pub fn blockers(graph: &Graph, link: Link, view: View, rect: Rect) -> Vec<Rect> {
    graph
        .nodes()
        .iter()
        .filter(|node| node.id != link.from.node && node.id != link.to.node)
        .filter_map(|node| node_rect(graph, node.id, view, rect))
        .collect()
}

/// True when the plain curve passes through a rectangle.
fn curve_hits(from: Pos2, to: Pos2, rect: Rect) -> bool {
    let controls = controls(from, to);
    (1..24).any(|step| rect.contains(point_at(controls, step as f32 / 24.0)))
}

/// The points a link draws: its two ends, plus **one bend** when the plain
/// curve would cross another node. The bend goes above or below the block,
/// whichever is nearer to the middle of the link, so the result is the same
/// on every frame.
pub fn route_points(from: Pos2, to: Pos2, blockers: &[Rect]) -> Vec<Pos2> {
    let hits: Vec<Rect> = blockers
        .iter()
        .copied()
        .filter(|rect| curve_hits(from, to, *rect))
        .collect();
    if hits.is_empty() {
        return vec![from, to];
    }
    let top = hits.iter().map(|r| r.top()).fold(f32::MAX, f32::min) - 16.0;
    let bottom = hits.iter().map(|r| r.bottom()).fold(f32::MIN, f32::max) + 16.0;
    let middle = (from.y + to.y) * 0.5;
    let bend_y = if (middle - top).abs() <= (bottom - middle).abs() {
        top
    } else {
        bottom
    };
    vec![from, pos2((from.x + to.x) * 0.5, bend_y), to]
}

/// Distance from a point to the drawn route, sampled.
pub fn distance_to_route(from: Pos2, to: Pos2, blockers: &[Rect], point: Pos2) -> f32 {
    let points = route_points(from, to, blockers);
    let mut best = f32::MAX;
    for pair in points.windows(2) {
        best = best.min(distance_to_segment(pair[0], pair[1], point));
    }
    best
}

/// The link under a screen point.
pub fn link_at(graph: &Graph, view: View, rect: Rect, point: Pos2) -> Option<Link> {
    graph.links().iter().copied().find(|link| {
        ends(graph, *link, view, rect).is_some_and(|(from, to)| {
            distance_to_route(from, to, &blockers(graph, *link, view, rect), point) <= 6.0
        })
    })
}

/// Colour of one link: accent when either end is picked or the line is hovered.
pub fn color(active: bool, dragging: bool, valid: bool) -> Color32 {
    if dragging && !valid {
        return theme::negative();
    }
    if active || dragging {
        theme::wire_active()
    } else {
        theme::wire()
    }
}

/// Width of one link.
pub fn width(dragging: bool) -> f32 {
    if dragging {
        theme::WIRE_WIDTH * 1.5
    } else {
        theme::WIRE_WIDTH
    }
}

/// Stroke of one link: accent when an end is active, thicker while dragging.
pub fn stroke(active: bool, dragging: bool) -> Stroke {
    Stroke::new(width(dragging), color(active, dragging, true))
}
