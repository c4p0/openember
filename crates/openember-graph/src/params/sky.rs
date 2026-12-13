//! The sky behind the volume and the ground under it.

use serde::{Deserialize, Serialize};

/// A vertical gradient sky, with optional grain and stars.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkyboxParams {
    /// Colour at the top of the sky.
    pub top: [f32; 3],
    /// Colour at the horizon.
    pub horizon: [f32; 3],
    /// Colour below the horizon.
    pub bottom: [f32; 3],
    /// How much of the sky colour is added, 0 turns the sky off.
    pub strength: f32,
    /// Seamless grain mixed into the sky, 0 is a clean gradient.
    pub noise: f32,
    /// How many stars show, 0 is none.
    pub stars: f32,
}

impl Default for SkyboxParams {
    fn default() -> Self {
        Self {
            top: [0.05, 0.09, 0.20],
            horizon: [0.42, 0.30, 0.32],
            bottom: [0.03, 0.03, 0.05],
            strength: 1.0,
            noise: 0.0,
            stars: 0.0,
        }
    }
}

impl SkyboxParams {
    /// A dusk sky: deep blue overhead, warm at the horizon, dark below.
    pub fn dusk() -> Self {
        Self {
            top: [0.045, 0.070, 0.190],
            horizon: [0.620, 0.300, 0.145],
            bottom: [0.030, 0.030, 0.045],
            strength: 0.85,
            noise: 0.0,
            stars: 0.0,
        }
    }

    /// The sky colour at a row of the frame, 0 at the top and 1 at the bottom,
    /// with the horizon on the middle row. The shader reads the same curve.
    pub fn sample_row(&self, row: f32) -> [f32; 3] {
        let row = row.clamp(0.0, 1.0);
        let (high, t) = if row <= 0.5 {
            (self.top, ((0.5 - row) / 0.5).powf(0.8))
        } else {
            (self.bottom, ((row - 0.5) / 0.5).powf(0.8))
        };
        let mut out = [0.0; 3];
        for channel in 0..3 {
            out[channel] = self.horizon[channel] + (high[channel] - self.horizon[channel]) * t;
        }
        out
    }

    /// The sky colour at a height, `up` from -1 (straight down) to 1 (straight
    /// up), the same as the shader.
    pub fn sample(&self, up: f32) -> [f32; 3] {
        let up = up.clamp(-1.0, 1.0);
        let (low, high, t) = if up >= 0.0 {
            (self.horizon, self.top, up)
        } else {
            (self.horizon, self.bottom, -up)
        };
        let mut out = [0.0; 3];
        for channel in 0..3 {
            out[channel] =
                (low[channel] + (high[channel] - low[channel]) * t) * self.strength.max(0.0);
        }
        out
    }

    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "gradient {:.2}{}{}",
            self.strength,
            if self.noise > 0.0 {
                format!(", grain {:.2}", self.noise)
            } else {
                String::new()
            },
            if self.stars > 0.0 {
                format!(", stars {:.2}", self.stars)
            } else {
                String::new()
            }
        )
    }
}

/// A floor under the volume, so the plume has something to cast on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GroundParams {
    /// Height of the plane in metres from the box centre.
    pub height: f32,
    /// Colour of the floor.
    pub color: [f32; 3],
    /// 0 is a mirror, 1 is fully matte.
    pub roughness: f32,
    /// True when the plume darkens the floor under it.
    pub receive_shadows: bool,
    /// How far the floor takes to fade into the sky, in metres. 0 is a hard
    /// edge.
    pub soft_edge: f32,
}

impl Default for GroundParams {
    fn default() -> Self {
        Self {
            height: -1.0,
            color: [0.16, 0.15, 0.15],
            roughness: 0.85,
            receive_shadows: true,
            soft_edge: 1.6,
        }
    }
}

impl GroundParams {
    /// One line for the read-only panel.
    pub fn summary(&self) -> String {
        format!(
            "floor at {:.2}, roughness {:.2}{}",
            self.height,
            self.roughness,
            if self.receive_shadows {
                ", takes shadows"
            } else {
                ", no shadows"
            }
        )
    }
}
