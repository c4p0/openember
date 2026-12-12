//! Source injection: one box of density, temperature and velocity, added to
//! the live fields in place.
//!
//! Additive: [`GpuSolver::inject_fields`] is a new method. No existing pass,
//! signature or behaviour changes, and an empty injection does nothing. The
//! plumbing lives in `inject_layout.rs`.

use openember_core::SimError;

use super::inject_layout::{InjectParts, InjectUniforms};
use super::{GpuSolver, ScalarBuffers, VelocityBuffers, WORKGROUP};

/// One box of cells to inject into the live fields.
pub struct FieldSource<'a> {
    /// First cell of the box, in cells.
    pub min: [u32; 3],
    /// Size of the box, in cells. A zero anywhere means an empty injection.
    pub size: [u32; 3],
    /// Density to add per cell, row-major over the box.
    pub density: &'a [f32],
    /// Temperature to add per cell, row-major over the box.
    pub temperature: &'a [f32],
    /// Velocity to pull each cell towards, row-major over the box.
    pub velocity: &'a [[f32; 3]],
    /// 0..=1 blend per cell: 0 keeps the old velocity, 1 takes the target.
    pub weight: &'a [f32],
}

/// The injection pipeline and its buffers.
pub(crate) struct InjectPass {
    pub(crate) parts: InjectParts,
}

impl InjectPass {
    /// Builds the pipeline once per solver.
    pub(crate) fn new(
        device: &wgpu::Device,
        velocity: &[VelocityBuffers; 2],
        scalars: &[ScalarBuffers; 2],
        bytes: u64,
        uniform_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            parts: super::inject_layout::build(device, velocity, scalars, bytes, uniform_layout),
        }
    }
}

impl GpuSolver {
    /// Adds density and temperature and blends velocity into the live fields
    /// for one box of cells, on the current parity.
    ///
    /// No stepping, no readback. A box with a zero size does nothing. A box
    /// that runs past the grid is clamped to it. Slice lengths must match the
    /// box cell count.
    pub fn inject_fields(&mut self, source: &FieldSource<'_>) -> Result<(), SimError> {
        let grid = self.grid.size;
        if source.size.contains(&0) {
            return Ok(());
        }
        let min = [
            source.min[0].min(grid[0]),
            source.min[1].min(grid[1]),
            source.min[2].min(grid[2]),
        ];
        let size = [
            source.size[0].min(grid[0] - min[0]),
            source.size[1].min(grid[1] - min[1]),
            source.size[2].min(grid[2] - min[2]),
        ];
        if size.contains(&0) {
            return Ok(());
        }
        let cells = (size[0] * size[1] * size[2]) as usize;
        for found in [
            source.density.len(),
            source.temperature.len(),
            source.velocity.len(),
            source.weight.len(),
        ] {
            if found != cells {
                return Err(SimError::DimensionMismatch {
                    expected: cells,
                    found,
                });
            }
        }
        let mut packed = Vec::with_capacity(cells * 6);
        for index in 0..cells {
            let v = source.velocity[index];
            packed.extend_from_slice(&[
                source.density[index],
                source.temperature[index],
                v[0],
                v[1],
                v[2],
                source.weight[index],
            ]);
        }
        self.queue
            .write_buffer(&self.inject.parts.source, 0, bytemuck::cast_slice(&packed));
        let uniforms = InjectUniforms {
            nx: grid[0],
            ny: grid[1],
            nz: grid[2],
            pad: 0,
            min: [min[0], min[1], min[2], 0],
            size: [size[0], size[1], size[2], 0],
        };
        self.queue
            .write_buffer(&self.inject.parts.uniform, 0, bytemuck::bytes_of(&uniforms));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("inject fields"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("inject pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.inject.parts.pipeline);
            pass.set_bind_group(0, &self.inject.parts.uniform_group, &[]);
            pass.set_bind_group(1, &self.inject.parts.groups[self.parity as usize], &[]);
            pass.dispatch_workgroups(
                size[0].div_ceil(WORKGROUP.0),
                size[1].div_ceil(WORKGROUP.1),
                size[2].div_ceil(WORKGROUP.2),
            );
        }
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }
}
