//! Which channels a force may touch.

use serde::{Deserialize, Serialize};

/// The channels a force may touch.
///
/// A force with every channel off does nothing. A force that touches only
/// density leaves the velocity field alone, and the other way round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelMask {
    /// Smoke density.
    pub density: bool,
    /// Heat.
    pub temperature: bool,
    /// The three velocity components, x, y and z.
    pub velocity: [bool; 3],
}

impl Default for ChannelMask {
    fn default() -> Self {
        Self::all()
    }
}

impl ChannelMask {
    /// Every channel on.
    pub const fn all() -> Self {
        Self {
            density: true,
            temperature: true,
            velocity: [true; 3],
        }
    }

    /// Every channel off: the force does nothing.
    pub const fn none() -> Self {
        Self {
            density: false,
            temperature: false,
            velocity: [false; 3],
        }
    }

    /// Velocity only, all three components.
    pub const fn velocity_only() -> Self {
        Self {
            density: false,
            temperature: false,
            velocity: [true; 3],
        }
    }

    /// True when no channel is on.
    pub fn is_empty(&self) -> bool {
        !self.density && !self.temperature && !self.velocity.iter().any(|&on| on)
    }

    /// True when every channel is on.
    pub fn is_all(&self) -> bool {
        self.density && self.temperature && self.velocity.iter().all(|&on| on)
    }

    /// Per-channel AND. The mask chain uses this to limit a force by the one
    /// upstream of it.
    pub fn and(self, other: Self) -> Self {
        Self {
            density: self.density && other.density,
            temperature: self.temperature && other.temperature,
            velocity: [
                self.velocity[0] && other.velocity[0],
                self.velocity[1] && other.velocity[1],
                self.velocity[2] && other.velocity[2],
            ],
        }
    }

    /// Bits for the solver: 1 density, 2 temperature, 4 x, 8 y, 16 z.
    pub fn bits(&self) -> u32 {
        let mut bits = 0;
        if self.density {
            bits |= 1;
        }
        if self.temperature {
            bits |= 2;
        }
        for (axis, on) in self.velocity.iter().enumerate() {
            if *on {
                bits |= 4 << axis;
            }
        }
        bits
    }

    /// Short text for the panel: `all`, `none`, or the channels that are on.
    pub fn label(&self) -> String {
        if self.is_all() {
            return "all".to_string();
        }
        if self.is_empty() {
            return "none".to_string();
        }
        let mut parts: Vec<String> = Vec::new();
        if self.density {
            parts.push("density".to_string());
        }
        if self.temperature {
            parts.push("temperature".to_string());
        }
        for (axis, name) in ["x", "y", "z"].iter().enumerate() {
            if self.velocity[axis] {
                parts.push(format!("velocity.{name}"));
            }
        }
        parts.join("+")
    }
}
