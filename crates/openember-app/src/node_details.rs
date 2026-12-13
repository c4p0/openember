//! The node details panel: the two filters, the override state of a row and
//! the rows that hold a key.
//!
//! The model lives in [`openember_ui::details`], so the panel, the shared row
//! helpers and the tests all use one copy. This module adds the app-side
//! storage and the map from keyed paths to row labels.

pub use openember_ui::details::{Filter, Override, States};

/// The state of a row, or `None` when the row was never touched.
pub fn state(states: &States, key: &str) -> Override {
    states.get(key).copied().unwrap_or_default()
}

/// One click on a row: the state moves on, and the new state comes back.
pub fn cycle(states: &mut States, key: &str) -> Override {
    let next = state(states, key).next();
    if next == Override::None {
        states.remove(key);
    } else {
        states.insert(key.to_string(), next);
    }
    next
}

/// The row labels of the paths the timeline holds a key on.
pub fn keyed_labels(labels: &[(&'static str, &'static str)], keyed: &[String]) -> Vec<String> {
    labels
        .iter()
        .filter(|(path, _)| keyed.iter().any(|keyed| keyed == path))
        .map(|(_, label)| label.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_override_state_cycles_through_the_three_states() {
        let mut states = States::new();
        assert_eq!(state(&states, "render.exposure"), Override::None);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::Timeline);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::Pinned);
        assert_eq!(cycle(&mut states, "render.exposure"), Override::None);
        // A row back at none leaves no entry behind.
        assert!(states.is_empty());
        // Two rows keep their own state.
        cycle(&mut states, "a");
        cycle(&mut states, "b");
        cycle(&mut states, "b");
        assert_eq!(state(&states, "a"), Override::Timeline);
        assert_eq!(state(&states, "b"), Override::Pinned);
    }

    #[test]
    fn the_three_states_are_easy_to_tell_apart() {
        let labels: Vec<&str> = Override::ALL.iter().map(|state| state.label()).collect();
        assert_eq!(labels, ["None", "Timeline", "Pinned"]);
        let glyphs: Vec<&str> = Override::ALL.iter().map(|state| state.glyph()).collect();
        for (index, glyph) in glyphs.iter().enumerate() {
            assert!(!glyph.is_empty());
            assert!(!glyphs[..index].contains(glyph), "{glyph} is used twice");
        }
        for state in Override::ALL {
            assert_eq!(Override::from_index(state.index()), state);
        }
        assert!(Override::Timeline.reads_timeline());
        assert!(!Override::Pinned.reads_timeline());
    }

    #[test]
    fn the_search_box_filters_rows_by_part_of_a_name() {
        let filter = Filter::default();
        assert!(!filter.active());
        assert!(filter.visible("Exposure", false));
        let filter = Filter {
            query: "expo".into(),
            keys_only: false,
        };
        assert!(filter.active());
        assert!(filter.visible("Exposure", false));
        assert!(!filter.visible("Bloom", false));
        let filter = Filter {
            query: "  BLOOM ".into(),
            keys_only: false,
        };
        assert!(filter.visible("Bloom threshold", false));
        assert!(!filter.visible("Exposure", false));
    }

    #[test]
    fn the_key_filter_shows_only_rows_with_a_key() {
        let filter = Filter {
            query: String::new(),
            keys_only: true,
        };
        assert!(filter.visible("Exposure", true));
        assert!(!filter.visible("Exposure", false));
        let filter = Filter {
            query: "bloom".into(),
            keys_only: true,
        };
        assert!(filter.visible("Bloom", true));
        assert!(!filter.visible("Bloom", false));
        assert!(!filter.visible("Exposure", true));
    }

    #[test]
    fn the_keyed_labels_are_the_labels_of_the_keyed_paths() {
        let labels = [
            ("sim.buoyancy", "Buoyancy"),
            ("sim.vorticity", "Vorticity"),
            ("sim.dt", "dt (s)"),
        ];
        let keyed = vec!["sim.dt".to_string(), "sim.buoyancy".to_string()];
        assert_eq!(
            keyed_labels(&labels, &keyed),
            vec!["Buoyancy".to_string(), "dt (s)".to_string()]
        );
        assert!(keyed_labels(&labels, &[]).is_empty());
    }
}
