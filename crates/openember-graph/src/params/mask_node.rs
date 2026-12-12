//! The volume mask: scales one channel inside a shape.

use serde::{Deserialize, Serialize};

use super::ShapeParams;

/// The channel a mask multiplies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskChannel {
    /// Smoke.
    #[default]
    Density,
    /// Heat.
    Temperature,
    /// Strength of the forces.
    Force,
}

impl MaskChannel {
    /// Word used in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Density => "density",
            Self::Temperature => "temperature",
            Self::Force => "force",
        }
    }
}

/// Parameter set of one Volume Mask node.
///
/// The shape comes from the Shape node linked to the mask's shape input; the
/// `shape` field is the fallback used when nothing is linked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumeMaskParams {
    /// Channel this mask multiplies.
    pub channel: MaskChannel,
    /// Multiplier inside the shape. 0 wipes the channel out.
    pub strength: f32,
    /// Multiply outside the shape instead.
    pub invert: bool,
    /// Shape used when no Shape node is linked.
    pub shape: ShapeParams,
}

impl Default for VolumeMaskParams {
    fn default() -> Self {
        Self {
            channel: MaskChannel::Density,
            strength: 0.0,
            invert: false,
            shape: ShapeParams::default(),
        }
    }
}

impl VolumeMaskParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "{} x{:.2}{}, {}",
            self.channel.label(),
            self.strength,
            if self.invert { " outside" } else { "" },
            self.shape.summary()
        )
    }
}
