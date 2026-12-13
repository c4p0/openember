//! The uniform, the bind group layout and the bind groups of the mask pass.
//!
//! Kept apart from `mask.rs` so each file stays short. Nothing here decides
//! what a mask does; it only builds the plumbing.

use bytemuck::{Pod, Zeroable};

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
    /// One factor buffer per slot, the size of the whole grid.
    pub(crate) factors: Vec<wgpu::Buffer>,
    /// Per slot, the two parity bind groups. Each one binds its own factor.
    pub(crate) groups: Vec<[wgpu::BindGroup; 2]>,
}

/// Builds the shader, the pipeline, the slots and the groups.
pub(crate) fn build(
    device: &wgpu::Device,
    velocity: &[VelocityBuffers; 2],
    scalars: &[ScalarBuffers; 2],
    bytes: u64,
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
    let factors: Vec<wgpu::Buffer> = (0..MAX_MASKS)
        .map(|index| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("mask factor {index}")),
                size: bytes,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
        .collect();
    let groups: Vec<[wgpu::BindGroup; 2]> = factors
        .iter()
        .map(|factor| {
            [0usize, 1].map(|parity| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("mask group"),
                    layout: &layout,
                    entries: &[
                        entry(12, &velocity[parity].x),
                        entry(13, &velocity[parity].y),
                        entry(14, &velocity[parity].z),
                        entry(15, &scalars[parity].density),
                        entry(16, &scalars[parity].temperature),
                        entry(38, factor),
                    ],
                })
            })
        })
        .collect();
    MaskParts {
        pipeline,
        uniforms,
        uniform_groups,
        factors,
        groups,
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
