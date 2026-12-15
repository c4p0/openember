//! A soft glow on the hot core, two blur levels, linear before the tone map.

use serde::{Deserialize, Serialize};

/// Radius of the wide blur at 1080p, in pixels (LOOK SPEC: 12 to 25).
const RADIUS_1080: f32 = 24.0;

/// Glow strength and the level where it starts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bloom {
    /// How much of the glow is added back (LOOK SPEC: 0.15 to 0.4).
    pub strength: f32,
    /// Linear luminance above which a pixel glows (LOOK SPEC: 1.0 to 1.5).
    pub threshold: f32,
}

impl Default for Bloom {
    fn default() -> Self {
        Self {
            strength: 0.25,
            threshold: 1.2,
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
        // Two blur levels: a tight core and a wider halo, both in linear light.
        let wide = ((RADIUS_1080 * height as f32 / 1080.0).round() as i32).max(2);
        let inner = (wide / 2).max(1);
        let mut small = bright.clone();
        blur_with_radius(width, height, &mut small, inner);
        blur_with_radius(width, height, &mut bright, wide);
        for (pixel, (near, far)) in pixels.iter_mut().zip(small.iter().zip(bright.iter())) {
            for channel in 0..3 {
                let glow = near[channel] * 0.6 + far[channel] * 0.4;
                pixel[channel] += glow * self.strength;
            }
        }
    }
}

/// Rec. 709 luminance.
pub(crate) fn luminance(pixel: [f32; 3]) -> f32 {
    0.2126 * pixel[0] + 0.7152 * pixel[1] + 0.0722 * pixel[2]
}

/// Separable box blur with one radius, in place.
pub(crate) fn blur_with_radius(width: usize, height: usize, pixels: &mut [[f32; 3]], radius: i32) {
    let mut rows = pixels.to_vec();
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0.0f32; 3];
            let mut count = 0.0;
            for step in -radius..=radius {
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
            for step in -radius..=radius {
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
