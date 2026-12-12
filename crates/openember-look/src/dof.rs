//! Depth of field: a blur that grows away from the focus distance.

use serde::{Deserialize, Serialize};

/// Largest blur radius, in pixels.
const MAX_RADIUS: f32 = 24.0;

/// Focus distance and how fast the blur grows.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dof {
    /// Distance from the camera that stays sharp, in metres.
    pub focus: f32,
    /// Blur radius per metre away from the focus.
    pub strength: f32,
}

impl Default for Dof {
    fn default() -> Self {
        Self {
            focus: 3.0,
            strength: 0.0,
        }
    }
}

impl Dof {
    /// Blur radius in pixels for a pixel at `depth`, in metres.
    pub fn radius(&self, depth: f32) -> f32 {
        if self.strength <= 0.0 || !depth.is_finite() {
            return 0.0;
        }
        ((depth - self.focus).abs() * self.strength).min(MAX_RADIUS)
    }

    /// Blurs `pixels` by the radius of each pixel's depth. Pixels at the focus
    /// distance keep their value.
    pub fn apply(&self, width: usize, height: usize, pixels: &mut [[f32; 3]], depth: &[f32]) {
        if self.strength <= 0.0 || width == 0 || height == 0 {
            return;
        }
        let source = pixels.to_vec();
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                let radius = self.radius(depth.get(index).copied().unwrap_or(self.focus));
                if radius < 0.5 {
                    continue;
                }
                // Eight taps on a circle of that radius, plus the centre.
                let mut sum = source[index];
                let mut count = 1.0;
                for step in 0..8 {
                    let angle = step as f32 * std::f32::consts::TAU / 8.0;
                    let sx = x as i32 + (angle.cos() * radius).round() as i32;
                    let sy = y as i32 + (angle.sin() * radius).round() as i32;
                    if sx < 0 || sy < 0 || sx >= width as i32 || sy >= height as i32 {
                        continue;
                    }
                    let value = source[sy as usize * width + sx as usize];
                    for channel in 0..3 {
                        sum[channel] += value[channel];
                    }
                    count += 1.0;
                }
                for channel in 0..3 {
                    pixels[index][channel] = sum[channel] / count;
                }
            }
        }
    }
}
