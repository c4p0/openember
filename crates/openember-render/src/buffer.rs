//! Renders one frame into host memory. Tests and headless export use this.

use crate::{RenderError, RenderSettings, VolumeRenderer};

/// Renders `renderer` into a new sRGB target and returns the pixels as RGBA8,
/// rows packed tightly from top to bottom.
pub fn render_to_buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &mut VolumeRenderer,
    width: u32,
    height: u32,
    settings: &RenderSettings,
    samples: u32,
) -> Result<Vec<u8>, RenderError> {
    let (display, _) = render_frame_to_buffer(
        device, queue, renderer, width, height, settings, samples, false,
    )?;
    Ok(display)
}

/// Renders one frame and reads back both outputs of the same render: the
/// display pixels and, when `hdr` is set, the linear radiance of the half-float
/// target.
///
/// The radiance has no exposure, white point, tone curve or dither, so a bright
/// flame keeps values above one. The tone pass still runs, so the display
/// pixels are exactly what the window shows.
#[allow(clippy::too_many_arguments)]
pub fn render_frame_to_buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &mut VolumeRenderer,
    width: u32,
    height: u32,
    settings: &RenderSettings,
    samples: u32,
    hdr: bool,
) -> Result<(Vec<u8>, Option<Vec<f32>>), RenderError> {
    let target = render_into(device, queue, renderer, width, height, settings, samples)?;
    let pixels = read_target(device, queue, &target, width, height)?;
    let radiance = if hdr {
        Some(renderer.read_hdr(device, queue)?)
    } else {
        None
    };
    Ok((pixels, radiance))
}

/// Draws the samples into a fresh sRGB target and returns it.
fn render_into(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &mut VolumeRenderer,
    width: u32,
    height: u32,
    settings: &RenderSettings,
    samples: u32,
) -> Result<wgpu::Texture, RenderError> {
    if width == 0 || height == 0 {
        return Err(RenderError::Readback("empty frame".to_string()));
    }
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("buffer target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());

    // Each call adds one blue-noise jittered camera and light sample to the
    // linear HDR history; the tone pass reads the averaged result, so the
    // image is tonemapped only after all samples have accumulated.
    for index in 0..samples.max(1) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("buffer sample"),
        });
        renderer.render(
            device,
            queue,
            &mut encoder,
            &view,
            None,
            [width, height],
            width as f32 / height as f32,
            1,
            settings,
            index == 0,
            true,
        );
        queue.submit(Some(encoder.finish()));
    }
    Ok(target)
}

/// Copies an sRGB target back to RGBA8 rows.
fn read_target(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, RenderError> {
    let bytes_per_row = (width * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("buffer readback"),
        size: u64::from(bytes_per_row) * u64::from(height),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("buffer copy"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: target,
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
    read_back(device, &readback, index, width, height, bytes_per_row)
}

/// Maps the readback buffer and copies the rows out without the padding.
fn read_back(
    device: &wgpu::Device,
    readback: &wgpu::Buffer,
    index: wgpu::SubmissionIndex,
    width: u32,
    height: u32,
    bytes_per_row: u32,
) -> Result<Vec<u8>, RenderError> {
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
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for row in mapped.chunks_exact(bytes_per_row as usize) {
        pixels.extend_from_slice(&row[..(width * 4) as usize]);
    }
    drop(mapped);
    readback.unmap();
    Ok(pixels)
}
