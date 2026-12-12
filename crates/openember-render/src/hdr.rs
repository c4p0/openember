//! Readback of the half-float radiance target, in linear light.
//!
//! The render pass writes the beauty pass into `Rgba16Float` before any exposure,
//! tone curve or dither runs, so this readback is the light the scene arrived
//! with. Values above one are kept: the file the EXR writer saves is not
//! display-referred.

use crate::RenderError;

/// Copies a `Rgba16Float` texture into host memory as RGBA `f32`, rows packed
/// from the top.
pub(crate) fn read_rgba16f(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Result<Vec<f32>, RenderError> {
    if width == 0 || height == 0 {
        return Err(RenderError::Readback("empty frame".to_string()));
    }
    let bytes_per_row = (width * 8).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("hdr readback"),
        size: u64::from(bytes_per_row) * u64::from(height),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("hdr copy"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    let index = queue.submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(index),
            timeout: None,
        })
        .map_err(|error| RenderError::Readback(error.to_string()))?;
    receiver
        .recv()
        .map_err(|error| RenderError::Readback(error.to_string()))?
        .map_err(|error| RenderError::Readback(format!("{error:?}")))?;
    let mapped = slice
        .get_mapped_range()
        .map_err(|error| RenderError::Readback(error.to_string()))?;

    let mut values = Vec::with_capacity((width * height * 4) as usize);
    for row in mapped.chunks_exact(bytes_per_row as usize) {
        let row = &row[..(width * 8) as usize];
        for texel in row.as_chunks::<8>().0 {
            for channel in texel.as_chunks::<2>().0 {
                let bits = u16::from_le_bytes([channel[0], channel[1]]);
                values.push(half_to_f32(bits));
            }
        }
    }
    drop(mapped);
    readback.unmap();
    Ok(values)
}

/// An IEEE 754 binary16 value as `f32`.
pub(crate) fn half_to_f32(bits: u16) -> f32 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exponent = i32::from((bits >> 10) & 0x1f);
    let mantissa = f32::from(bits & 0x03ff);
    if exponent == 0 {
        // A subnormal half, or zero.
        sign * mantissa * 2f32.powi(-24)
    } else if exponent == 0x1f {
        if mantissa == 0.0 {
            sign * f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        sign * (1.0 + mantissa / 1024.0) * 2f32.powi(exponent - 15)
    }
}

#[cfg(test)]
mod tests {
    use super::half_to_f32;

    #[test]
    fn halves_decode_to_their_values() {
        for (bits, expected) in [
            (0x0000u16, 0.0f32),
            (0x3c00, 1.0),
            (0x4000, 2.0),
            (0x4200, 3.0),
            (0x7bff, 65504.0),
            (0xbc00, -1.0),
            (0x0001, 5.960_464_5e-8),
        ] {
            let value = half_to_f32(bits);
            assert!(
                (value - expected).abs() <= expected.abs() * 1.0e-6 + 1.0e-12,
                "{bits:#06x} decoded to {value}, expected {expected}"
            );
        }
        assert!(half_to_f32(0x7c00).is_infinite());
        assert!(half_to_f32(0x7c01).is_nan());
    }
}
