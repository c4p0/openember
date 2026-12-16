//! Where the panels sit, how far a divider may move, and the status bar text.
//!
//! The window is one body rect split into four panels: the node graph and the
//! node info on the left, one above the other, the viewport on the right, and
//! the timeline editor across the bottom. A divider drag only changes a share,
//! and a share is clamped, so no panel can be dragged to nothing.
//!
//! The same module formats the numbers of the status bar, so the window and
//! its tests agree on the text.

use egui::{Rect, pos2};
use openember_library::settings::Splits;

/// Narrowest the graph column may get, in logical points.
pub const GRAPH_MIN: f32 = 280.0;
/// Narrowest the viewport may get, in logical points.
pub const VIEWPORT_MIN: f32 = 320.0;
/// Shortest the node graph and the node info may each get.
pub const ROW_MIN: f32 = 140.0;
/// Shortest the timeline editor may get.
pub const TIMELINE_MIN: f32 = 150.0;
/// Tallest the timeline editor may get.
pub const TIMELINE_MAX: f32 = 460.0;
/// Width of a divider strip the pointer can grab.
pub const HANDLE: f32 = 6.0;
/// Height of a panel header row.
pub const HEADER: f32 = 26.0;

/// Which panel a handle asked to fill the window body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    /// The node graph canvas.
    Graph,
    /// The node info rows.
    NodeInfo,
    /// The render view.
    Viewport,
    /// The timeline editor.
    Timeline,
}

/// The rect of each panel for one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The node graph canvas.
    pub graph: Rect,
    /// The node info rows.
    pub info: Rect,
    /// The render view, below its tab row.
    pub viewport: Rect,
    /// The timeline editor.
    pub timeline: Rect,
}

/// The split sizes of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Share of the body width the graph column takes.
    pub graph_share: f32,
    /// Share of the graph column the node graph takes.
    pub top_share: f32,
    /// Height of the timeline editor.
    pub timeline: f32,
    /// A panel the user filled the body with, if any.
    pub maximized: Option<Pane>,
    /// Which panel content sits in each slot: top left, bottom left,
    /// viewport, timeline. The move icon swaps two entries.
    pub slots: [Pane; 4],
}

impl Default for Layout {
    fn default() -> Self {
        let splits = Splits::default();
        Self {
            graph_share: splits.graph,
            top_share: splits.top,
            timeline: splits.timeline,
            maximized: None,
            slots: [Pane::Graph, Pane::NodeInfo, Pane::Viewport, Pane::Timeline],
        }
    }
}

impl Layout {
    /// Reads the saved splits, clamping anything a broken file left out of
    /// range.
    pub fn from_settings(splits: &Splits) -> Self {
        let fallback = Splits::default();
        let share = |value: f32, default: f32| {
            if value.is_finite() && (0.0..=1.0).contains(&value) {
                value
            } else {
                default
            }
        };
        let timeline = if splits.timeline.is_finite()
            && (TIMELINE_MIN..=TIMELINE_MAX).contains(&splits.timeline)
        {
            splits.timeline
        } else if splits.timeline.is_finite()
            && splits.timeline > 0.0
            && splits.timeline < TIMELINE_MIN
        {
            TIMELINE_MIN
        } else {
            fallback.timeline
        };
        Self {
            graph_share: share(splits.graph, fallback.graph),
            top_share: share(splits.top, fallback.top),
            timeline,
            maximized: None,
            slots: [Pane::Graph, Pane::NodeInfo, Pane::Viewport, Pane::Timeline],
        }
    }

    /// The lines the settings file keeps.
    pub fn to_settings(self) -> Splits {
        Splits {
            graph: self.graph_share,
            top: self.top_share,
            timeline: self.timeline,
        }
    }

    /// The whole body split into the four panels. A maximized panel takes the
    /// whole body and the others get nothing.
    pub fn frame(self, body: Rect) -> Frame {
        if let Some(pane) = self.maximized {
            let only = |slot: usize| {
                if self.slots[slot] == pane {
                    body
                } else {
                    Rect::NOTHING
                }
            };
            return Frame {
                graph: only(0),
                info: only(1),
                viewport: only(2),
                timeline: only(3),
            };
        }
        let timeline = self.timeline_rect(body);
        let rest = Rect::from_min_max(body.min, pos2(body.max.x, timeline.min.y));
        let (column, viewport) = self.columns(rest);
        let (graph, info) = self.rows(column);
        Frame {
            graph,
            info,
            viewport,
            timeline,
        }
    }

    /// The graph column and the viewport, given the area above the timeline.
    pub fn columns(self, body: Rect) -> (Rect, Rect) {
        let width = body.width();
        if width <= 1.0 {
            return (Rect::NOTHING, Rect::NOTHING);
        }
        let column = column_width(width, self.graph_share);
        let graph = Rect::from_min_max(body.min, pos2(body.min.x + column, body.max.y));
        let viewport = Rect::from_min_max(pos2(body.min.x + column, body.min.y), body.max);
        (graph, viewport)
    }

    /// The node graph and the node info inside the graph column.
    pub fn rows(self, column: Rect) -> (Rect, Rect) {
        let height = column.height();
        if height <= 1.0 {
            return (Rect::NOTHING, Rect::NOTHING);
        }
        let top = row_height(height, self.top_share);
        let graph = Rect::from_min_max(column.min, pos2(column.max.x, column.min.y + top));
        let info = Rect::from_min_max(pos2(column.min.x, column.min.y + top), column.max);
        (graph, info)
    }

    /// The timeline editor along the bottom, at the given body height.
    pub fn timeline_rect(self, body: Rect) -> Rect {
        let limit = (body.height() - ROW_MIN - HEADER).max(TIMELINE_MIN);
        let height = self.timeline.clamp(TIMELINE_MIN, TIMELINE_MAX.min(limit));
        Rect::from_min_max(pos2(body.min.x, body.max.y - height), body.max)
    }

    /// The rect of one panel's content, wherever the move icon has put it.
    pub fn pane_rect(&self, frame: &Frame, pane: Pane) -> Rect {
        let slot = self.slots.iter().position(|p| *p == pane).unwrap_or(0);
        match slot {
            0 => frame.graph,
            1 => frame.info,
            2 => frame.viewport,
            _ => frame.timeline,
        }
    }

    /// Swaps the slots of two panels.
    pub fn swap_panes(&mut self, a: Pane, b: Pane) {
        let Some(ia) = self.slots.iter().position(|p| *p == a) else {
            return;
        };
        let Some(ib) = self.slots.iter().position(|p| *p == b) else {
            return;
        };
        self.slots.swap(ia, ib);
    }

    /// The move icon: swaps this panel with the next one in the cycle.
    pub fn move_pane_on(&mut self, pane: Pane) {
        let next = match pane {
            Pane::Graph => Pane::NodeInfo,
            Pane::NodeInfo => Pane::Viewport,
            Pane::Viewport => Pane::Timeline,
            Pane::Timeline => Pane::Graph,
        };
        self.swap_panes(pane, next);
    }

    /// Moves the divider between the graph column and the viewport.
    pub fn drag_columns(&mut self, body: Rect, dx: f32) {
        let width = body.width();
        if width <= 1.0 || !dx.is_finite() {
            return;
        }
        let current = column_width(width, self.graph_share);
        let next = column_width(width, (current + dx) / width);
        self.graph_share = (next / width).clamp(0.05, 0.95);
    }

    /// Moves the divider between the node graph and the node info.
    pub fn drag_rows(&mut self, column: Rect, dy: f32) {
        let height = column.height();
        if height <= 1.0 || !dy.is_finite() {
            return;
        }
        let current = row_height(height, self.top_share);
        let next = row_height(height, (current + dy) / height);
        self.top_share = (next / height).clamp(0.05, 0.95);
    }

    /// Moves the divider at the top of the timeline editor.
    pub fn drag_timeline(&mut self, body: Rect, dy: f32) {
        if !dy.is_finite() {
            return;
        }
        let limit = TIMELINE_MAX.min((body.height() - ROW_MIN - HEADER).max(TIMELINE_MIN));
        self.timeline = (self.timeline - dy).clamp(TIMELINE_MIN, limit);
    }
}

/// The graph column width for a body width and a share, between the two
/// minimums.
fn column_width(width: f32, share: f32) -> f32 {
    let share = if share.is_finite() { share } else { 0.36 };
    let wanted = width * share;
    let widest = (width - VIEWPORT_MIN).max(GRAPH_MIN.min(width));
    wanted.clamp(GRAPH_MIN.min(width).min(widest), widest)
}

/// The node graph height for a column height and a share, between the two
/// minimums.
fn row_height(height: f32, share: f32) -> f32 {
    let share = if share.is_finite() { share } else { 0.6 };
    let wanted = height * share;
    let shortest = ROW_MIN.min(height);
    let tallest = (height - ROW_MIN).max(shortest);
    wanted.clamp(shortest, tallest)
}

/// The numbers the status bar shows. `None` is a figure this build does not
/// have, which the bar writes as `-`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StatusFacts {
    /// Video memory in use, in bytes.
    pub vram_used: Option<u64>,
    /// Video memory the device has, in bytes.
    pub vram_total: Option<u64>,
    /// Device use in percent.
    pub gpu_percent: Option<f32>,
    /// Mean solver step time in milliseconds.
    pub sim_ms: Option<f32>,
    /// Render time of the last frame in milliseconds.
    pub render_ms: Option<f32>,
    /// Interface frames per second.
    pub ui_fps: Option<f32>,
    /// Sprites drawn on the last frame.
    pub particles: Option<usize>,
}

/// Bytes as whole megabytes, or `-`.
pub fn megabytes(bytes: Option<u64>) -> String {
    match bytes {
        Some(bytes) => format!("{}", bytes / (1024 * 1024)),
        None => "-".to_string(),
    }
}

/// A time in milliseconds with two decimals, or `-`.
pub fn millis(ms: Option<f32>) -> String {
    match ms {
        Some(ms) if ms.is_finite() => format!("{ms:.2}"),
        _ => "-".to_string(),
    }
}

/// A percentage with no decimals, or `-`.
pub fn percent(value: Option<f32>) -> String {
    match value {
        Some(value) if value.is_finite() => format!("{value:.0}"),
        _ => "-".to_string(),
    }
}

/// A frame rate with no decimals, or `-`.
pub fn per_second(value: Option<f32>) -> String {
    match value {
        Some(value) if value.is_finite() && value > 0.0 => format!("{value:.0}"),
        _ => "-".to_string(),
    }
}

/// A count with thousands separators, or `-`.
pub fn count(value: Option<usize>) -> String {
    match value {
        Some(value) => {
            let digits = value.to_string();
            let mut out = String::with_capacity(digits.len() + digits.len() / 3);
            for (index, ch) in digits.chars().enumerate() {
                if index > 0 && (digits.len() - index).is_multiple_of(3) {
                    out.push(',');
                }
                out.push(ch);
            }
            out
        }
        None => "-".to_string(),
    }
}

/// The one line of the status bar.
pub fn status_line(facts: &StatusFacts) -> String {
    format!(
        "VRAM {} / {} MB  ·  GPU {} %  ·  Sim {} ms  ·  Render {} ms  ·  UI {} fps  ·  {} particles",
        megabytes(facts.vram_used),
        megabytes(facts.vram_total),
        percent(facts.gpu_percent),
        millis(facts.sim_ms),
        millis(facts.render_ms),
        per_second(facts.ui_fps),
        count(facts.particles),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1600.0, 900.0))
    }

    #[test]
    fn the_four_panels_fill_the_body_without_a_gap() {
        let layout = Layout::default();
        let frame = layout.frame(body());
        assert_eq!(frame.viewport.max.x, 1600.0);
        assert_eq!(frame.viewport.min.x, frame.graph.max.x);
        assert_eq!(frame.graph.max.y, frame.info.min.y);
        assert_eq!(frame.timeline.max.y, 900.0);
        assert_eq!(frame.timeline.min.y, frame.viewport.max.y);
        assert!(frame.viewport.width() >= VIEWPORT_MIN);
        assert!(frame.graph.width() >= GRAPH_MIN);
    }

    #[test]
    fn a_dragged_divider_resizes_and_stops_at_the_minimums() {
        let mut layout = Layout::default();
        let area = body();
        let before = layout.columns(area).0.width();
        layout.drag_columns(area, 120.0);
        let wider = layout.columns(area).0.width();
        assert!(
            wider > before + 100.0,
            "the column grew: {before} to {wider}"
        );

        // Dragging far right stops when the viewport reaches its minimum.
        layout.drag_columns(area, 5000.0);
        let (column, viewport) = layout.columns(area);
        assert!(
            (1600.0 - column.width() - VIEWPORT_MIN).abs() < 0.5,
            "the viewport keeps its minimum: {}",
            viewport.width()
        );

        // Dragging far left stops at the graph minimum.
        layout.drag_columns(area, -5000.0);
        let (column, viewport) = layout.columns(area);
        assert!(
            (column.width() - GRAPH_MIN).abs() < 0.5,
            "the graph keeps its minimum: {}",
            column.width()
        );
        assert!(viewport.width() > 0.0);
    }

    #[test]
    fn a_small_window_still_gives_both_columns_a_width() {
        let layout = Layout::default();
        let small = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(400.0, 300.0));
        let (column, viewport) = layout.columns(small);
        assert!(column.width() > 0.0 && viewport.width() > 0.0);
        assert!((column.width() + viewport.width() - 400.0).abs() < 0.5);
    }

    #[test]
    fn the_timeline_stops_at_its_minimum_and_its_maximum() {
        let mut layout = Layout::default();
        let area = body();
        layout.drag_timeline(area, -5000.0);
        assert_eq!(layout.timeline, TIMELINE_MAX);
        layout.drag_timeline(area, 5000.0);
        assert_eq!(layout.timeline, TIMELINE_MIN);
        let frame = layout.frame(area);
        assert!(frame.viewport.height() > ROW_MIN);
    }

    #[test]
    fn a_maximized_panel_takes_the_whole_body() {
        let mut layout = Layout {
            maximized: Some(Pane::Viewport),
            ..Layout::default()
        };
        let frame = layout.frame(body());
        assert_eq!(frame.viewport, body());
        assert_eq!(frame.graph, Rect::NOTHING);
        layout.maximized = Some(Pane::Timeline);
        let frame = layout.frame(body());
        assert_eq!(frame.timeline, body());
    }

    #[test]
    fn the_move_icon_swaps_two_panels() {
        let mut layout = Layout::default();
        let before = layout.frame(body());
        layout.move_pane_on(Pane::Graph);
        let after = layout.frame(body());
        assert_eq!(layout.pane_rect(&after, Pane::Graph), before.info);
        assert_eq!(layout.pane_rect(&after, Pane::NodeInfo), before.graph);
        layout.swap_panes(Pane::Viewport, Pane::Timeline);
        let swapped = layout.frame(body());
        assert_eq!(layout.pane_rect(&swapped, Pane::Viewport), before.timeline);
        assert_eq!(layout.pane_rect(&swapped, Pane::Timeline), before.viewport);
    }

    #[test]
    fn the_splits_survive_a_settings_save_and_load() {
        let mut layout = Layout::default();
        layout.drag_columns(body(), 90.0);
        layout.drag_rows(
            Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(600.0, 700.0)),
            -60.0,
        );
        layout.drag_timeline(body(), -40.0);
        assert_ne!(layout, Layout::default());

        let settings = openember_library::Settings {
            splits: layout.to_settings(),
            ..Default::default()
        };
        let path = std::env::temp_dir().join(format!(
            "openember-splits-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        settings.save(&path).expect("the settings file is written");
        let back = openember_library::Settings::load(&path);
        let _ = std::fs::remove_file(&path);
        let read = Layout::from_settings(&back.splits);
        assert_eq!(read.graph_share, layout.graph_share);
        assert_eq!(read.top_share, layout.top_share);
        assert_eq!(read.timeline, layout.timeline);
    }

    #[test]
    fn a_broken_settings_file_gives_the_defaults() {
        let odd = Splits {
            graph: f32::NAN,
            top: 40.0,
            timeline: -5.0,
        };
        let layout = Layout::from_settings(&odd);
        let fallback = Layout::default();
        assert_eq!(layout.graph_share, fallback.graph_share);
        assert_eq!(layout.top_share, fallback.top_share);
        assert_eq!(layout.timeline, fallback.timeline);
    }

    #[test]
    fn the_status_bar_writes_the_numbers_the_embergen_way() {
        let facts = StatusFacts {
            vram_used: Some(128 * 1024 * 1024),
            vram_total: Some(256 * 1024 * 1024),
            gpu_percent: None,
            sim_ms: Some(12.345),
            render_ms: Some(3.5),
            ui_fps: Some(59.6),
            particles: Some(12_345),
        };
        assert_eq!(
            status_line(&facts),
            "VRAM 128 / 256 MB  ·  GPU - %  ·  Sim 12.35 ms  ·  Render 3.50 ms  ·  UI 60 fps  ·  12,345 particles"
        );
        // With nothing measured yet every figure is a dash.
        assert_eq!(
            status_line(&StatusFacts::default()),
            "VRAM - / - MB  ·  GPU - %  ·  Sim - ms  ·  Render - ms  ·  UI - fps  ·  - particles"
        );
        assert_eq!(millis(Some(0.0)), "0.00");
        assert_eq!(millis(Some(f32::NAN)), "-");
        assert_eq!(megabytes(Some(1024 * 1024 - 1)), "0");
    }
}
