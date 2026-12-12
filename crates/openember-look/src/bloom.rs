//! A soft glow on the brightest parts.

use serde::{Deserialize, Serialize};

/// Radius of the box blur, in pixels.
const RADIUS: i32 = 6;

/// Glow strength and the level where it starts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bloom {
    /// How much of the glow is added back.
    pub strength: f32,
    /// Luminance above which a pixel glows.
    pub threshold: f32,
}

impl Default for Bloom {
    fn default() -> Self {
        Self {
            strength: 0.35,
            threshold: 1.0,
        }
    }
}

impl Bloom {
    /// Adds the blurred bright parts back into `pixels`. A black frame stays
    /// black.
    pub fn apply(&self, width: usize, height: usize, pixels: &mut [[f32; 3]]) {
        if self.strength <= 0.0 || width == 0 || height == 0 {
            return;
        }
        let mut bright = vec![[0.0f32; 3]; width * height];
        for (slot, pixel) in bright.iter_mut().zip(pixels.iter()) {
            let luma = luminance(*pixel);
            if luma > self.threshold {
                *slot = *pixel;
            }
        }
        blur(width, height, &mut bright);
        for (pixel, glow) in pixels.iter_mut().zip(bright.iter()) {
            for channel in 0..3 {
                pixel[channel] += glow[channel] * self.strength;
            }
        }
    }
}

/// Rec. 709 luminance.
pub(crate) fn luminance(pixel: [f32; 3]) -> f32 {
    0.2126 * pixel[0] + 0.7152 * pixel[1] + 0.0722 * pixel[2]
}

/// Separable box blur, in place.
pub(crate) fn blur(width: usize, height: usize, pixels: &mut [[f32; 3]]) {
    let mut rows = pixels.to_vec();
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0.0f32; 3];
            let mut count = 0.0;
            for step in -RADIUS..=RADIUS {
                let sx = x as i32 + step;
                if sx < 0 || sx >= width as i32 {
                    continue;
                }
                let value = pixels[y * width + sx as usize];
                for channel in 0..3 {
                    sum[channel] += value[channel];
                }
                count += 1.0;
            }
            for channel in 0..3 {
                rows[y * width + x][channel] = sum[channel] / count;
            }
        }
    }
    for x in 0..width {
        for y in 0..height {
            let mut sum = [0.0f32; 3];
            let mut count = 0.0;
            for step in -RADIUS..=RADIUS {
                let sy = y as i32 + step;
                if sy < 0 || sy >= height as i32 {
                    continue;
                }
                let value = rows[sy as usize * width + x];
                for channel in 0..3 {
                    sum[channel] += value[channel];
                }
                count += 1.0;
            }
            for channel in 0..3 {
                pixels[y * width + x][channel] = sum[channel] / count;
            }
        }
    }
}
