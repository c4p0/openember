//! The two filters of the node details panel and the override state of a row.
//!
//! The panel sets the filter and the states once a frame. Every row asks
//! [`row_visible`] before it draws, and draws [`chip`] after its value, so the
//! search box, the key filter and the three-state menu work on every row that
//! uses the shared row helpers.
//!
//! The state machine is pure, so the panel and the tests use the same code.

use std::collections::BTreeMap;

use egui::{RichText, Ui};

use crate::theme;

/// How a row gets its value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Override {
    /// No override: the node's own value.
    #[default]
    None,
    /// The timeline's keys drive the value.
    Timeline,
    /// The value the artist set stays put.
    Pinned,
}

impl Override {
    /// The three states, in the order of the cycle.
    pub const ALL: [Self; 3] = [Self::None, Self::Timeline, Self::Pinned];

    /// The name in the row's menu.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Timeline => "Timeline",
            Self::Pinned => "Pinned",
        }
    }

    /// The mark on the row: one glyph per state, so the three are easy to tell
    /// apart at a glance.
    pub fn glyph(self) -> &'static str {
        match self {
            Self::None => "·",
            Self::Timeline => "◆",
            Self::Pinned => "▮",
        }
    }

    /// The state after one click: none, then timeline, then pinned, then none.
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::Timeline,
            Self::Timeline => Self::Pinned,
            Self::Pinned => Self::None,
        }
    }

    /// 0, 1 or 2.
    pub fn index(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Timeline => 1,
            Self::Pinned => 2,
        }
    }

    /// The state of an index.
    pub fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Timeline,
            2 => Self::Pinned,
            _ => Self::None,
        }
    }

    /// True when the state reads the timeline.
    pub fn reads_timeline(self) -> bool {
        self == Self::Timeline
    }
}

/// The override state of every row, by row key.
pub type States = BTreeMap<String, Override>;

/// What a click on a row asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAction {
    /// The next override state.
    Cycle,
    /// Back to the default of the row.
    Reset,
    /// A new value inside the range of the row.
    Randomize,
}

/// The filter of the panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Text typed in the search box.
    pub query: String,
    /// True when only rows with a key show.
    pub keys_only: bool,
}

impl Filter {
    /// True when a filter hides anything.
    pub fn active(&self) -> bool {
        !self.query.trim().is_empty() || self.keys_only
    }

    /// True when a row shows: its name holds the query, and it has a key when
    /// the key filter is on.
    pub fn visible(&self, label: &str, has_key: bool) -> bool {
        if self.keys_only && !has_key {
            return false;
        }
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            return true;
        }
        label.to_lowercase().contains(&query)
    }
}

/// What the panel handed to the rows this frame.
#[derive(Clone, Debug, Default)]
struct Shared {
    filter: Filter,
    /// The rows that hold a key, by label.
    keyed: Vec<String>,
    states: States,
    /// The row the artist clicked this frame, and what the click asked for.
    action: Option<(String, RowAction)>,
    /// A row the panel has to bring into view.
    scroll: Option<String>,
}

fn store(ctx: &egui::Context) -> Shared {
    ctx.data(|data| data.get_temp::<Shared>(egui::Id::NULL))
        .unwrap_or_default()
}

/// Hands the filter, the keyed rows and the states to the rows.
pub fn set(ctx: &egui::Context, filter: Filter, keyed: &[String], states: &States) {
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::NULL,
            Shared {
                filter,
                keyed: keyed.to_vec(),
                states: states.clone(),
                action: None,
                scroll: None,
            },
        )
    });
}

/// The row the artist clicked this frame, and what the click asked for.
pub fn take_action(ctx: &egui::Context) -> Option<(String, RowAction)> {
    ctx.data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        let action = shared.action.take();
        data.insert_temp(egui::Id::NULL, shared);
        action
    })
}

/// The state of one row.
pub fn state(ctx: &egui::Context, label: &str) -> Override {
    store(ctx).states.get(label).copied().unwrap_or_default()
}

/// Asks the panel to bring one row into view on the next frame. The parameter
/// palette uses it after it picks a row.
pub fn focus_row(ctx: &egui::Context, label: &str) {
    ctx.data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        shared.scroll = Some(label.to_string());
        data.insert_temp(egui::Id::NULL, shared);
    });
}

/// Brings the row that was asked for into view. Every row calls it after it
/// draws its value.
pub fn arrived(ui: &Ui, label: &str) {
    let pending = ui
        .ctx()
        .data(|data| data.get_temp::<Shared>(egui::Id::NULL))
        .and_then(|shared| shared.scroll);
    if pending.as_deref() != Some(label) {
        return;
    }
    ui.scroll_to_rect(ui.min_rect(), Some(egui::Align::Center));
    ui.ctx().data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        shared.scroll = None;
        data.insert_temp(egui::Id::NULL, shared);
    });
}

/// True when a row draws: it holds the query, and the key filter allows it.
pub fn row_visible(ui: &Ui, label: &str) -> bool {
    let shared = store(ui.ctx());
    let has_key = shared.keyed.iter().any(|keyed| keyed == label);
    shared.filter.visible(label, has_key)
}

/// True while a filter is set, so a panel can drop the rows that carry no
/// name, such as a header.
pub fn filtering(ctx: &egui::Context) -> bool {
    let filter = store(ctx).filter;
    !filter.query.trim().is_empty() || filter.keys_only
}

/// Records a click on one row.
fn note(ui: &Ui, label: &str, action: RowAction) {
    ui.ctx().data_mut(|data| {
        let mut shared = data.get_temp::<Shared>(egui::Id::NULL).unwrap_or_default();
        if action == RowAction::Cycle {
            let next = shared.states.get(label).copied().unwrap_or_default().next();
            if next == Override::None {
                shared.states.remove(label);
            } else {
                shared.states.insert(label.to_string(), next);
            }
        }
        shared.action = Some((label.to_string(), action));
        data.insert_temp(egui::Id::NULL, shared);
    });
}

/// The small state chip at the end of a row. A click cycles the state.
pub fn chip(ui: &mut Ui, label: &str) {
    let state = state(ui.ctx(), label);
    let colour = match state {
        Override::None => theme::faint(),
        Override::Timeline => theme::accent(),
        Override::Pinned => theme::notice(),
    };
    let text = RichText::new(state.glyph())
        .size(theme::FONT_SMALL)
        .color(colour);
    if ui
        .add(
            egui::Button::new(text)
                .frame(false)
                .min_size(egui::vec2(14.0, 18.0)),
        )
        .on_hover_text(format!(
            "{}: click for {}",
            state.label(),
            state.next().label()
        ))
        .clicked()
    {
        note(ui, label, RowAction::Cycle);
    }
    // The menu of the row: back to the default, or a new value in its range.
    let menu = RichText::new("⋮")
        .size(theme::FONT_SMALL)
        .color(theme::faint());
    let response = ui
        .add(
            egui::Button::new(menu)
                .frame(false)
                .min_size(egui::vec2(12.0, 18.0)),
        )
        .on_hover_text("reset this row, or randomize it inside its range");
    response.context_menu(|ui| {
        ui.label(
            RichText::new(format!("{}: {}", label, state.label()))
                .size(theme::FONT_SMALL)
                .color(theme::faint()),
        );
        if ui.button("Reset to the default").clicked() {
            note(ui, label, RowAction::Reset);
            ui.close();
        }
        if ui.button("Randomize inside the range").clicked() {
            note(ui, label, RowAction::Randomize);
            ui.close();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_machine_cycles_and_returns_home() {
        let mut state = Override::None;
        state = state.next();
        assert_eq!(state, Override::Timeline);
        state = state.next();
        assert_eq!(state, Override::Pinned);
        state = state.next();
        assert_eq!(state, Override::None);
        for option in Override::ALL {
            assert_eq!(Override::from_index(option.index()), option);
        }
        assert_eq!(Override::from_index(7), Override::None);
        assert!(Override::Timeline.reads_timeline());
        assert!(!Override::Pinned.reads_timeline());
    }

    #[test]
    fn the_three_states_read_apart() {
        let labels: Vec<&str> = Override::ALL.iter().map(|s| s.label()).collect();
        assert_eq!(labels, ["None", "Timeline", "Pinned"]);
        let glyphs: Vec<&str> = Override::ALL.iter().map(|s| s.glyph()).collect();
        for (index, glyph) in glyphs.iter().enumerate() {
            assert!(!glyph.is_empty());
            assert!(!glyphs[..index].contains(glyph), "{glyph} is used twice");
        }
    }

    #[test]
    fn the_filters_keep_the_rows_that_match() {
        let filter = Filter::default();
        assert!(!filter.active());
        assert!(filter.visible("Exposure", false));
        let filter = Filter {
            query: " EXP ".into(),
            keys_only: false,
        };
        assert!(filter.active());
        assert!(filter.visible("Exposure", false));
        assert!(!filter.visible("Bloom", false));
        let filter = Filter {
            query: String::new(),
            keys_only: true,
        };
        assert!(filter.visible("Exposure", true));
        assert!(!filter.visible("Exposure", false));
    }
}
