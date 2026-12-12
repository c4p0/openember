//! How density falls off towards the edge of a shape.

use serde::{Deserialize, Serialize};

/// Kind of falloff a shape uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FalloffMode {
    /// The whole shape injects at full strength.
    #[default]
    None,
    /// Strength drops from the centre towards the surface over `distance`.
    Radial,
}

impl FalloffMode {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Radial => "radial",
        }
    }
}

/// A falloff mode and the distance over which it acts.
///
/// A radial falloff of zero distance is the same as no falloff. The falloff is
/// measured from the surface inwards, so a thick shape keeps its full strength
/// in the middle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Falloff {
    /// Mode.
    pub mode: FalloffMode,
    /// Distance in metres from the surface where the strength is zero.
    pub distance: f32,
}

impl Falloff {
    /// No falloff.
    pub const fn none() -> Self {
        Self {
            mode: FalloffMode::None,
            distance: 0.0,
        }
    }

    /// A radial falloff over `distance` metres.
    pub const fn radial(distance: f32) -> Self {
        Self {
            mode: FalloffMode::Radial,
            distance,
        }
    }

    /// True when this falloff changes the shape of the injected volume.
    pub fn is_active(&self) -> bool {
        self.mode == FalloffMode::Radial && self.distance > 0.0
    }
}
