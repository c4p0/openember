//! Colliders: solid cells that the smoke cannot enter.
//!
//! Additive: [`GpuSolver::apply_colliders`] is a new method. No existing pass,
//! signature or behaviour changes, and an empty collider list does nothing.
//! The plumbing lives in `collider_layout.rs`.

use openember_core::SimError;

use super::collider_layout::{ColliderParts, ColliderUniforms, MAX_COLLIDERS};
use super::{GpuSolver, ScalarBuffers, VelocityBuffers, WORKGROUP};

/// One collider, as a solid mask over the whole grid.
pub struct ColliderField<'a> {
    /// One value per cell, row-major with x fastest, the same order as the
    /// solver's fields. 1.0 is solid, 0.0 is free.
    pub solid: &'a [f32],
    /// When `Some`, the collider is one way: it only stops flow that moves
    /// along this axis (a positive dot), and lets flow the other way pass.
    pub one_way: Option<[f32; 3]>,
    /// Share of the normal velocity a hit gives back, 0 to 1.
    pub bounce: f32,
    /// Share of the sliding velocity the surface removes, 0 to 1.
    pub friction: f32,
    /// Clear smoke and heat in every free cell that touches the solid.
    pub kill_on_contact: bool,
    /// Downward pull near the surface, 0 for none.
    pub gravity: f32,
}

impl<'a> ColliderField<'a> {
    /// A solid mask that swallows flow, with no feel of its own.
    pub fn new(solid: &'a [f32], one_way: Option<[f32; 3]>) -> Self {
        Self {
            solid,
            one_way,
            bounce: 0.0,
            friction: 0.2,
            kill_on_contact: false,
            gravity: 0.0,
        }
    }

    /// The same solid, with the feel of a hit.
    pub fn with_feel(mut self, bounce: f32, friction: f32, kill_on_contact: bool) -> Self {
        self.bounce = bounce.clamp(0.0, 1.0);
        self.friction = friction.clamp(0.0, 1.0);
        self.kill_on_contact = kill_on_contact;
        self
    }

    /// The same solid, pulling the smoke near it downwards.
    pub fn with_gravity(mut self, gravity: f32) -> Self {
        self.gravity = gravity.max(0.0);
        self
    }
}

/// The collider pipeline and its buffers.
pub(crate) struct ColliderPass {
    pub(crate) parts: ColliderParts,
}

impl ColliderPass {
    /// Builds the pipeline once per solver.
    pub(crate) fn new(
        device: &wgpu::Device,
        velocity: &[VelocityBuffers; 2],
        scalars: &[ScalarBuffers; 2],
        bytes: u64,
        uniform_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            parts: super::collider_layout::build(device, velocity, scalars, bytes, uniform_layout),
        }
    }
}

impl GpuSolver {
    /// Pushes the live fields out of the colliders, on the current parity.
    ///
    /// A solid cell loses its velocity, density and temperature. A one-way
    /// collider only removes the velocity along its axis, and clears the
    /// scalars only when the flow is entering. No stepping, no readback.
    pub fn apply_colliders(&mut self, colliders: &[ColliderField<'_>]) -> Result<(), SimError> {
        let cells = self.cells as usize;
        let count = colliders.len().min(MAX_COLLIDERS);
        if count == 0 {
            return Ok(());
        }
        for field in colliders.iter().take(count) {
            if field.solid.len() != cells {
                return Err(SimError::DimensionMismatch {
                    expected: cells,
                    found: field.solid.len(),
                });
            }
        }
        let [nx, ny, nz] = self.grid.size;
        for (slot, field) in colliders.iter().take(count).enumerate() {
            self.queue.write_buffer(
                &self.collider.parts.masks[slot],
                0,
                bytemuck::cast_slice(field.solid),
            );
            let axis = match field.one_way {
                Some(normal) => unit(normal),
                None => None,
            };
            let uniforms = ColliderUniforms {
                nx,
                ny,
                nz,
                one_way: u32::from(axis.is_some()),
                axis: axis.unwrap_or([0.0; 4]),
                feel: [
                    field.bounce.clamp(0.0, 1.0),
                    field.friction.clamp(0.0, 1.0),
                    if field.kill_on_contact { 1.0 } else { 0.0 },
                    field.gravity.max(0.0),
                ],
                slab_start: 0,
                slab_depth: 0,
                pad0: 0,
                pad1: 0,
            };
            self.queue.write_buffer(
                &self.collider.parts.uniforms[slot],
                0,
                bytemuck::bytes_of(&uniforms),
            );
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("apply colliders"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("collider pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.collider.parts.pipeline);
            for slot in 0..count {
                pass.set_bind_group(0, &self.collider.parts.uniform_groups[slot], &[]);
                pass.set_bind_group(
                    1,
                    &self.collider.parts.groups[slot][self.parity as usize],
                    &[],
                );
                pass.dispatch_workgroups(
                    nx.div_ceil(WORKGROUP.0),
                    ny.div_ceil(WORKGROUP.1),
                    nz.div_ceil(WORKGROUP.2),
                );
            }
        }
        let index = self.queue.submit(Some(encoder.finish()));
        self.wait(index)
            .map_err(|error| SimError::Backend(error.to_string()))
    }
}

/// Unit normal as `[x, y, z, 0]`, or `None` when the axis has no length.
fn unit(normal: [f32; 3]) -> Option<[f32; 4]> {
    let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if !length.is_finite() || length <= 1.0e-6 {
        return None;
    }
    Some([
        normal[0] / length,
        normal[1] / length,
        normal[2] / length,
        0.0,
    ])
}
