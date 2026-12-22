//! The uniform, the bind group layout and the bind groups of the collider pass.
//!
//! Kept apart from `collider.rs` so each file stays short. Nothing here decides
//! what a collider does; it only builds the plumbing.
//!
//! The solid mask of a collider travels as one buffer per z slab, with one
//! plane of halo on either side so a lookup across a seam sees the same cell a
//! whole-grid buffer would give.

use bytemuck::{Pod, Zeroable};

use super::host_copy::HostCopy;
use super::slabs::SlabPlan;
use super::{ScalarBuffers, VelocityBuffers};

/// The byte layout that matches the WGSL `Uniforms` struct.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct ColliderUniforms {
    pub(crate) nx: u32,
    pub(crate) ny: u32,
    pub(crate) nz: u32,
    pub(crate) one_way: u32,
    pub(crate) axis: [f32; 4],
    /// x bounce, y friction, z kill on contact, w unused.
    pub(crate) feel: [f32; 4],
    pub(crate) slab_start: u32,
    pub(crate) slab_depth: u32,
    pub(crate) pad0: u32,
    pub(crate) pad1: u32,
}

/// Colliders one command buffer can run.
pub(crate) const MAX_COLLIDERS: usize = 8;

/// Everything the collider dispatches need.
pub(crate) struct ColliderParts {
    pub(crate) pipeline: wgpu::ComputePipeline,
    pub(crate) uniforms: Vec<wgpu::Buffer>,
    pub(crate) uniform_groups: Vec<wgpu::BindGroup>,
    layout: wgpu::BindGroupLayout,
    /// The slots a scene has used so far. A slot is a value a cell, so a scene
    /// without colliders makes none.
    pub(crate) slots: Vec<SolidSlot>,
    /// How one collider's solid mask is cut along z.
    pub(crate) plan: SlabPlan,
}

/// The device memory of one collider.
pub(crate) struct SolidSlot {
    /// One solid buffer per z slab. Each holds a low halo plane, the slab's own
    /// planes, then a high halo plane.
    pub(crate) solids: Vec<wgpu::Buffer>,
    /// One bind group per slab, over its own solid buffer.
    pub(crate) groups: Vec<wgpu::BindGroup>,
    /// The mask those buffers hold.
    pub(crate) sent: HostCopy,
}

impl ColliderParts {
    /// Makes the slots up to `count`.
    pub(crate) fn ensure_slots(
        &mut self,
        device: &wgpu::Device,
        velocity: &VelocityBuffers,
        scalars: &ScalarBuffers,
        grid: [u32; 3],
        count: usize,
    ) {
        let plane_bytes = (grid[0] as u64 * grid[1] as u64 * 4).max(4);
        for index in self.slots.len()..count.min(MAX_COLLIDERS) {
            let solids: Vec<wgpu::Buffer> = (0..self.plan.count)
                .map(|slab| {
                    let (_, depth) = self.plan.range(slab, grid[2] as u64);
                    device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some(&format!("collider solid {index} slab {slab}")),
                        size: ((depth + 2) * plane_bytes).max(4),
                        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    })
                })
                .collect();
            let groups = solids
                .iter()
                .map(|solid| {
                    device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("collider group"),
                        layout: &self.layout,
                        entries: &[
                            entry(12, &velocity.x),
                            entry(13, &velocity.y),
                            entry(14, &velocity.z),
                            entry(15, &scalars.density),
                            entry(16, &scalars.temperature),
                            entry(37, solid),
                        ],
                    })
                })
                .collect();
            self.slots.push(SolidSlot {
                solids,
                groups,
                sent: HostCopy::default(),
            });
        }
    }
}

/// The plan for one solid mask: one value a cell, cut along z so no slab goes
/// over `limit` bytes, including the two halo planes each one carries.
pub(crate) fn solid_plan(grid: [u32; 3], limit: u64) -> SlabPlan {
    let plane = (grid[0] as u64 * grid[1] as u64 * 4).max(4);
    // The halo planes count against the same limit, so plan the body under what
    // is left. At least one body plane always fits.
    let body = limit.saturating_sub(2 * plane).max(plane);
    SlabPlan::new(grid[2] as u64, plane, body)
}

/// Builds the shader and the pipeline. The slots wait for a collider.
pub(crate) fn build(
    device: &wgpu::Device,
    grid: [u32; 3],
    limit: u64,
    uniform_layout: &wgpu::BindGroupLayout,
) -> ColliderParts {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("collider pass"),
        source: wgpu::ShaderSource::Wgsl(include_str!("collider.wgsl").into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("collider layout"),
        entries: &[
            storage(12, false),
            storage(13, false),
            storage(14, false),
            storage(15, false),
            storage(16, false),
            storage(37, true),
        ],
    });
    let pipeline = super::pipeline(device, &shader, uniform_layout, &layout, "apply_colliders");
    let uniforms: Vec<wgpu::Buffer> = (0..MAX_COLLIDERS)
        .map(|index| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("collider uniform {index}")),
                size: std::mem::size_of::<ColliderUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
        .collect();
    let uniform_groups = uniforms
        .iter()
        .map(|buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("collider uniform group"),
                layout: uniform_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            })
        })
        .collect();
    let plan = solid_plan(grid, limit);
    ColliderParts {
        pipeline,
        uniforms,
        uniform_groups,
        layout,
        slots: Vec::new(),
        plan,
    }
}

fn storage(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn entry(binding: u32, buffer: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_collider_larger_than_the_device_limit_plans_more_than_one_slab() {
        let grid = [512u32, 512, 512];
        let limit = 128u64 * 1024 * 1024;
        let plan = solid_plan(grid, limit);
        assert!(
            plan.count > 1,
            "512 cubed needs more than one solid slab, got {}",
            plan.count
        );
        let plane_bytes = 512u64 * 512 * 4;
        for slab in 0..plan.count {
            let (_, depth) = plan.range(slab, 512);
            // The body and its two halo planes must fit together.
            assert!(
                (depth + 2) * plane_bytes <= limit,
                "slab {slab} takes {} bytes",
                (depth + 2) * plane_bytes
            );
        }
    }

    #[test]
    fn a_small_collider_stays_in_one_slab() {
        let plan = solid_plan([128, 128, 128], 128 * 1024 * 1024);
        assert_eq!(plan.count, 1);
    }
}
