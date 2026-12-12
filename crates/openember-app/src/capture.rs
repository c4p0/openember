//! The headless capture: a frame drawn into an offscreen texture, saved as pixels.

use crate::app::{AppError, State};

impl State {
    /// Draws one frame into an offscreen texture and returns its RGBA8 pixels.
    /// No window and no surface are needed.
    pub(crate) fn capture(&mut self, width: u32, height: u32) -> Result<Vec<u8>, AppError> {
        let (width, height) = (width.max(1), height.max(1));
        self.size = [width, height];
        // Two frames so the panels lay out, then the frame that is saved.
        for _ in 0..2 {
            let input = self.raw_input();
            self.run_frame(input)?;
        }
        let input = self.raw_input();
        let (full, ui_output) = self.run_frame(input)?;
        let egui::FullOutput {
            textures_delta,
            shapes,
            ..
        } = full;
        let pixels_per_point = self.egui_ctx.pixels_per_point();
        let paint_jobs = self.egui_ctx.tessellate(shapes, pixels_per_point);
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui shot target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let bytes_per_row = (width * 4).div_ceil(256) * 256;
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui shot readback"),
            size: bytes_per_row as u64 * height as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ui shot"),
            });
        let (user_command_buffers, _) = self.paint(&mut encoder, &view, &ui_output, &paint_jobs)?;
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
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
        let index = self.queue.submit(
            user_command_buffers
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );
        let slice = readback.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| AppError::Surface(error.to_string()))?;
        receiver
            .recv()
            .map_err(|error| AppError::Surface(error.to_string()))?
            .map_err(|error| AppError::Surface(format!("{error:?}")))?;
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        {
            let mapped = slice
                .get_mapped_range()
                .map_err(|error| AppError::Surface(error.to_string()))?;
            for row in mapped.chunks_exact(bytes_per_row as usize) {
                rgba.extend_from_slice(&row[..(width * 4) as usize]);
            }
        }
        readback.unmap();
        for id in &textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        Ok(rgba)
    }
}
