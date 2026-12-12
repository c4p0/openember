//! Turns a linear HDR frame into a display frame.

use crate::light::glow;
use crate::settings::Look;

/// Bloom, then depth of field, then tone mapping, then the background where
/// nothing was drawn. The result is in 0..1.
pub fn grade(
    width: usize,
    height: usize,
    hdr: &[[f32; 3]],
    depth: &[f32],
    look: &Look,
) -> Vec<[f32; 3]> {
    grade_with_world(width, height, hdr, depth, &[], look)
}

/// The same as [`grade`], with the world position of each pixel so the lights
/// can brighten the smoke they sit in.
///
/// `world` is either empty, or one entry per pixel; `None` means the ray hit
/// nothing.
pub fn grade_with_world(
    width: usize,
    height: usize,
    hdr: &[[f32; 3]],
    depth: &[f32],
    world: &[Option<[f32; 3]>],
    look: &Look,
) -> Vec<[f32; 3]> {
    let pixels_len = width * height;
    let mut frame: Vec<[f32; 3]> = hdr.iter().copied().take(pixels_len).collect();
    frame.resize(pixels_len, [0.0; 3]);
    let lit = world.len() == pixels_len && !look.lights.is_empty();

    if lit {
        for (index, pixel) in frame.iter_mut().enumerate() {
            if let Some(point) = world[index] {
                let radiance = glow(&look.lights, point);
                for channel in 0..3 {
                    pixel[channel] *= 1.0 + radiance[channel];
                }
            }
        }
    }

    look.bloom.apply(width, height, &mut frame);
    look.dof.apply(width, height, &mut frame, depth);

    let mut out = Vec::with_capacity(pixels_len);
    for y in 0..height {
        let v = if height > 1 {
            1.0 - y as f32 / (height - 1) as f32
        } else {
            1.0
        };
        let behind = look.background.color(v);
        for x in 0..width {
            let index = y * width + x;
            // The background shows only where nothing was drawn and nothing
            // glowed into it, so bloom can still spill onto dark pixels.
            let empty = hdr
                .get(index)
                .is_none_or(|pixel| pixel.iter().all(|&value| value <= 0.0))
                && frame[index].iter().all(|&value| value <= 0.0);
            let pixel = if empty { behind } else { frame[index] };
            out.push(look.tonemap.apply(pixel));
        }
    }
    out
}
