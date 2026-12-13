//! Per-cell masks: multiply density, temperature or velocity in place.
//!
//! Additive: [`GpuSolver::apply_masks`] is a new method. No existing pass,
//! signature or behaviour changes, and an empty mask list does nothing. The
//! plumbing lives in `mask_layout.rs`.

use openember_core::SimError;

use super::mask_layout::{MAX_MASKS, MaskParts, MaskUniforms};
use super::{GpuSolver, ScalarBuffers, VelocityBuffers, WORKGROUP};

/// One per-cell mask applied to the live fields.
pub struct MaskField<'a> {
    /// One factor per cell, row-major with x fastest, the same order as the
    /// solver's fields. Values are clamped to 0..=1 on the device.
    pub factor: &'a [f32],
    /// Channels this mask multiplies: bit 1 density, bit 2 temperature,
    /// bit 4 velocity x, bit 8 velocity y, bit 16 velocity z.
    pub channels: u32,
}

/// The mask pipeline and its buffers.
pub(crate) struct MaskPass {
    pub(crate) parts: MaskParts,
}

impl MaskPass {
    /// Builds the pipeline once per solver.
    pub(crate) fn new(
        device: &wgpu::Device,
        velocity: &[VelocityBuffers; 2],
        scalars: &[ScalarBuffers; 2],
        grid: [u32; 3],
        limit: u64,
        uniform_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            parts: super::mask_layout::build(
                device,
                velocity,
                scalars,
                grid,
                limit,
                uniform_layout,
            ),
        }
    }
}

impl GpuSolver {
    /// Multiplies the live fields by each mask, on the current parity, in the
    /// order given.
    ///
    /// No stepping, no readback. A mask with no channel bit does nothing. A
    /// factor slice must hold one value per cell. At most eight masks run in
    /// one call.
    pub fn apply_masks(&mut self, masks: &[MaskField<'_>]) -> Result<(), SimError> {
        let cells = self.cells as usize;
        let count = masks.len().min(MAX_MASKS);
        if count == 0 {
            return Ok(());
        }
        for field in masks.iter().take(count) {
            if field.factor.len() != cells {
                return Err(SimError::DimensionMismatch {
                    expected: cells,
                    found: field.factor.len(),
                });
            }
        }
        let [nx, ny, nz] = self.grid.size;
        let plane = (nx * ny) as usize;
        let plan = self.mask.parts.plan;
        let mut ran = 0;
        for field in masks.iter().take(count) {
            if field.channels == 0 {
                continue;
            }
            // One slab at a time: write the slab's factor, then dispatch the
            // slab's planes and wait, so the next slab reads its own cells.
            for slab in 0..plan.count {
                let (start, depth) = plan.range(slab, nz as u64);
                let first = start as usize * plane;
                let take = depth as usize * plane;
                self.queue.write_buffer(
                    &self.mask.parts.factors[ran][slab as usize],
                    0,
                    bytemuck::cast_slice(&field.factor[first..first + take]),
                );
                let uniforms = MaskUniforms {
                    nx,
                    ny,
                    nz,
                    channels: field.channels,
                    slab_start: start as u32,
                    slab_depth: depth as u32,
                    pad0: 0,
                    pad1: 0,
                };
                self.queue.write_buffer(
                    &self.mask.parts.uniforms[ran],
                    0,
                    bytemuck::bytes_of(&uniforms),
                );
                let mut encoder =
                    self.device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("mask slab"),
                        });
                {
                    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                        label: Some("mask pass"),
                        timestamp_writes: None,
                    });
                    pass.set_pipeline(&self.mask.parts.pipeline);
                    pass.set_bind_group(0, &self.mask.parts.uniform_groups[ran], &[]);
                    pass.set_bind_group(
                        1,
                        &self.mask.parts.groups[ran][slab as usize][self.parity as usize],
                        &[],
                    );
                    pass.dispatch_workgroups(
                        nx.div_ceil(WORKGROUP.0),
                        ny.div_ceil(WORKGROUP.1),
                        (depth as u32).div_ceil(WORKGROUP.2),
                    );
                }
                let index = self.queue.submit(Some(encoder.finish()));
                self.wait(index)
                    .map_err(|error| SimError::Backend(error.to_string()))?;
            }
            ran += 1;
        }
        Ok(())
    }
}
