//! What sits behind the smoke.

use serde::{Deserialize, Serialize};

/// A flat colour, or a gradient from the bottom of the frame to the top.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Background {
    /// One colour everywhere.
    Flat([f32; 3]),
    /// `bottom` at 0, `top` at 1.
    Gradient {
        /// Colour at the top of the frame.
        top: [f32; 3],
        /// Colour at the bottom of the frame.
        bottom: [f32; 3],
    },
}

impl Default for Background {
    fn default() -> Self {
        Self::Gradient {
            top: [0.020, 0.024, 0.032],
            bottom: [0.005, 0.005, 0.007],
        }
    }
}

impl Background {
    /// Colour at `v`, where 0 is the bottom of the frame and 1 the top.
    pub fn color(&self, v: f32) -> [f32; 3] {
        let t = v.clamp(0.0, 1.0);
        match *self {
            Self::Flat(color) => color,
            Self::Gradient { top, bottom } => [
                bottom[0] + (top[0] - bottom[0]) * t,
                bottom[1] + (top[1] - bottom[1]) * t,
                bottom[2] + (top[2] - bottom[2]) * t,
            ],
        }
    }

    /// Word used in the UI and in the document.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Flat(_) => "flat",
            Self::Gradient { .. } => "gradient",
        }
    }
}
