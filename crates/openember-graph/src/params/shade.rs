//! The material of the smoke.

use serde::{Deserialize, Serialize};

/// The colour and quality of the volume's surface.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShadeParams {
    /// The colour the smoke scatters.
    pub albedo: [f32; 3],
    /// How much light the smoke scatters back.
    pub scatter: f32,
    /// How dark the shadow side goes, 1 keeps the full shadow.
    pub shadow_density: f32,
    /// A multiplier on the fire the volume gives off.
    pub emission_scale: f32,
    /// March steps on each ray, 0 picks steps from the quality setting.
    pub steps: u32,
    /// Off gives a steady image with banding, on trades the bands for grain.
    pub jitter: bool,
}

impl Default for ShadeParams {
    fn default() -> Self {
        Self {
            albedo: [0.66, 0.68, 0.72],
            scatter: 1.0,
            shadow_density: 1.0,
            emission_scale: 1.0,
            steps: 0,
            jitter: true,
        }
    }
}

impl ShadeParams {
    /// One line for the node chip.
    pub fn summary(&self) -> String {
        let steps = if self.steps == 0 {
            "auto".to_string()
        } else {
            self.steps.to_string()
        };
        let jitter = if self.jitter { "jitter" } else { "steady" };
        format!(
            "albedo {:.2} · scatter {:.2} · {steps} steps · {jitter}",
            self.albedo[0], self.scatter
        )
    }

    /// March steps this node asks for, or 0 for the quality setting.
    pub fn steps_or_zero(&self) -> u32 {
        self.steps.min(512)
    }
}
