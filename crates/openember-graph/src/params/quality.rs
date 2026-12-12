//! The four quality levels: a grid resolution and a substep count together.
//!
//! A level is only a shorthand. The Simulation node still stores the two
//! numbers, so a scene that was saved at a custom resolution and substep count
//! stays exactly as it was.

use serde::{Deserialize, Serialize};

/// One of the four quality levels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    /// 48 cells on the longest axis, one substep.
    Low,
    /// 64 cells, two substeps.
    #[default]
    Medium,
    /// 96 cells, two substeps.
    High,
    /// 128 cells, four substeps.
    Ultra,
}

impl Quality {
    /// Every level, cheapest first.
    pub const ALL: [Quality; 4] = [Self::Low, Self::Medium, Self::High, Self::Ultra];

    /// Word shown on the button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Ultra => "Ultra",
        }
    }

    /// Cells on the longest axis.
    pub fn resolution(self) -> u32 {
        match self {
            Self::Low => 48,
            Self::Medium => 64,
            Self::High => 96,
            Self::Ultra => 128,
        }
    }

    /// Solver substeps per step.
    pub fn substeps(self) -> u32 {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 2,
            Self::Ultra => 4,
        }
    }

    /// What the level costs, in one short line.
    pub fn cost(self) -> &'static str {
        match self {
            Self::Low => "fastest, softest detail",
            Self::Medium => "balanced, twice the work of Low",
            Self::High => "crisper plumes, four times Low",
            Self::Ultra => "slowest, finest detail",
        }
    }

    /// Button text, for example `Low 48/1`.
    pub fn button(self) -> String {
        format!("{} {}/{}", self.label(), self.resolution(), self.substeps())
    }

    /// The level that matches a resolution and substep count, if any.
    pub fn from_settings(resolution: u32, substeps: u32) -> Option<Quality> {
        Self::ALL
            .into_iter()
            .find(|quality| quality.resolution() == resolution && quality.substeps() == substeps)
    }

    /// Parses `low`, `medium`, `high` or `ultra`, in any case.
    pub fn from_name(name: &str) -> Option<Quality> {
        let name = name.trim().to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|quality| quality.label().to_ascii_lowercase() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_has_its_own_resolution_and_cost() {
        assert_eq!(Quality::Low.resolution(), 48);
        assert_eq!(Quality::Ultra.resolution(), 128);
        assert_eq!(
            Quality::ALL.map(Quality::substeps),
            [1, 2, 2, 4],
            "substeps per level"
        );
        for quality in Quality::ALL {
            assert!(!quality.cost().is_empty());
            assert_eq!(Quality::from_name(quality.label()), Some(quality));
        }
    }

    #[test]
    fn a_custom_pair_matches_no_level() {
        assert_eq!(Quality::from_settings(128, 2), None);
        assert_eq!(Quality::from_settings(96, 4), None);
        assert_eq!(Quality::from_settings(64, 2), Some(Quality::Medium));
    }
}
