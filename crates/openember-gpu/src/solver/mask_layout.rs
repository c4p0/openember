//! The uniform, the bind group layout and the bind groups of the mask pass.
//!
//! Kept apart from `mask.rs` so each file stays short. Nothing here decides
//! what a mask does; it only builds the plumbing.

use bytemuck::{Pod, Zeroable};

use super::slabs::SlabPlan;
use super::{ScalarBuffers, VelocityBuffers};

/// The byte layout that matches the WGSL `Uniforms` struct.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct MaskUniforms {
    pub(crate) nx: u32,
    pub(crate) ny: u32,
    pub(crate) nz: u32,
    pub(crate) channels: u32,
    pub(crate) slab_start: u32,
    pub(crate) slab_depth: u32,
    pub(crate) pad0: u32,
    pub(crate) pad1: u32,
}

/// Masks one command buffer can run.
pub(crate) const MAX_MASKS: usize = 8;

/// Everything the mask dispatches need.
pub(crate) struct MaskParts {
    pub(crate) pipeline: wgpu::ComputePipeline,
    pub(crate) uniforms: Vec<wgpu::Buffer>,
    pub(crate) uniform_groups: Vec<wgpu::BindGroup>,
    /// Per slot, one factor buffer per z slab.
    pub(crate) factors: Vec<Vec<wgpu::Buffer>>,
    /// Per slot, per slab, the two parity bind groups. Each binds its own
    /// factor slab.
    pub(crate) groups: Vec<Vec<[wgpu::BindGroup; 2]>>,
    /// How one mask's factor is cut along z.
    pub(crate) plan: SlabPlan,
}

/// The plan for one factor buffer: one value a cell, cut along z so no slab
/// goes over `limit` bytes.
pub(crate) fn factor_plan(grid: [u32; 3], limit: u64) -> SlabPlan {
    let plane = grid[0] as u64 * grid[1] as u64;
    SlabPlan::new(grid[2] as u64, (plane * 4).max(4), limit)
}

/// Builds the shader, the pipeline, the slots and the groups.
pub(crate) fn build(
    device: &wgpu::Device,
    velocity: &[VelocityBuffers; 2],
    scalars: &[ScalarBuffers; 2],
    grid: [u32; 3],
    limit: u64,
    uniform_layout: &wgpu::BindGroupLayout,
) -> MaskParts {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("mask pass"),
        source: wgpu::ShaderSource::Wgsl(include_str!("mask.wgsl").into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("mask layout"),
        entries: &[
            storage(12, false),
            storage(13, false),
            storage(14, false),
            storage(15, false),
            storage(16, false),
            storage(38, true),
        ],
    });
    let pipeline = super::pipeline(device, &shader, uniform_layout, &layout, "apply_masks");
    let uniforms: Vec<wgpu::Buffer> = (0..MAX_MASKS)
        .map(|index| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("mask uniform {index}")),
                size: std::mem::size_of::<MaskUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
        .collect();
    let uniform_groups = uniforms
        .iter()
        .map(|buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("mask uniform group"),
                layout: uniform_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            })
        })
        .collect();
    let plan = factor_plan(grid, limit);
    let plane_bytes = (grid[0] as u64 * grid[1] as u64 * 4).max(4);
    let mut factors: Vec<Vec<wgpu::Buffer>> = Vec::with_capacity(MAX_MASKS);
    let mut groups: Vec<Vec<[wgpu::BindGroup; 2]>> = Vec::with_capacity(MAX_MASKS);
    for index in 0..MAX_MASKS {
        let mut slots = Vec::with_capacity(plan.count as usize);
        let mut pairs = Vec::with_capacity(plan.count as usize);
        for slab in 0..plan.count {
            let (_, depth) = plan.range(slab, grid[2] as u64);
            let factor = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("mask factor {index} slab {slab}")),
                size: (depth * plane_bytes).max(4),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let pair = [0usize, 1].map(|parity| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("mask group"),
                    layout: &layout,
                    entries: &[
                        entry(12, &velocity[parity].x),
                        entry(13, &velocity[parity].y),
                        entry(14, &velocity[parity].z),
                        entry(15, &scalars[parity].density),
                        entry(16, &scalars[parity].temperature),
                        entry(38, &factor),
                    ],
                })
            });
            slots.push(factor);
            pairs.push(pair);
        }
        factors.push(slots);
        groups.push(pairs);
    }
    MaskParts {
        pipeline,
        uniforms,
        uniform_groups,
        factors,
        groups,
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
    fn a_mask_larger_than_the_device_limit_plans_more_than_one_slab() {
        let grid = [512u32, 512, 512];
        let limit = 128u64 * 1024 * 1024;
        let plan = factor_plan(grid, limit);
        assert!(
            plan.count > 1,
            "512 cubed needs more than one factor slab, got {}",
            plan.count
        );
        let plane_bytes = 512u64 * 512 * 4;
        for slab in 0..plan.count {
            let (_, depth) = plan.range(slab, 512);
            assert!(
                depth * plane_bytes <= limit,
                "slab {slab} takes {} bytes",
                depth * plane_bytes
            );
        }
    }

    #[test]
    fn a_small_mask_stays_in_one_slab() {
        let plan = factor_plan([128, 128, 128], 128 * 1024 * 1024);
        assert_eq!(plan.count, 1);
    }
}
