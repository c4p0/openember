//! The uniform, the bind group layout and the bind groups of the inject pass.
//!
//! Kept apart from `inject.rs` so each file stays short.

use bytemuck::{Pod, Zeroable};

use super::{ScalarBuffers, VelocityBuffers};

/// The byte layout that matches the WGSL `Uniforms` struct.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct InjectUniforms {
    pub(crate) nx: u32,
    pub(crate) ny: u32,
    pub(crate) nz: u32,
    pub(crate) pad: u32,
    pub(crate) min: [u32; 4],
    pub(crate) size: [u32; 4],
    pub(crate) slab_start: u32,
    pub(crate) slab_depth: u32,
    pub(crate) pad0: u32,
    pub(crate) pad1: u32,
}

/// Everything the injection dispatch needs.
pub(crate) struct InjectParts {
    pub(crate) pipeline: wgpu::ComputePipeline,
    pub(crate) uniform: wgpu::Buffer,
    pub(crate) uniform_group: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    /// The source buffer, sized to the largest box so far, and its bind group.
    /// None before the first injection.
    pub(crate) source: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    /// Cells one slab of the source may hold.
    pub(crate) slab_cells: u64,
    /// The packed source of one slab, kept so its memory is used again.
    pub(crate) packed: Vec<f32>,
}

/// Bytes a cell of the source takes: density, temperature, velocity x, y, z
/// and weight.
const CELL_BYTES: u64 = 24;

impl InjectParts {
    /// Makes the source buffer hold `cells` cells, up to one slab.
    pub(crate) fn ensure_source(
        &mut self,
        device: &wgpu::Device,
        velocity: &VelocityBuffers,
        scalars: &ScalarBuffers,
        cells: u64,
    ) {
        let needed = cells.min(self.slab_cells).max(1) * CELL_BYTES;
        if self
            .source
            .as_ref()
            .is_some_and(|(buffer, _)| buffer.size() >= needed)
        {
            return;
        }
        // Some room to grow, so a source that swells does not make a new buffer
        // every frame.
        let size = (needed / CELL_BYTES * 3 / 2).min(self.slab_cells).max(1) * CELL_BYTES;
        let source = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("inject source"),
            size: size.max(needed),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("inject group"),
            layout: &self.layout,
            entries: &[
                entry(12, &velocity.x),
                entry(13, &velocity.y),
                entry(14, &velocity.z),
                entry(15, &scalars.density),
                entry(16, &scalars.temperature),
                entry(36, &source),
            ],
        });
        self.source = Some((source, group));
    }
}

/// Builds the shader, the pipeline and the uniform.
pub(crate) fn build(
    device: &wgpu::Device,
    source_bytes: u64,
    uniform_layout: &wgpu::BindGroupLayout,
) -> InjectParts {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("inject pass"),
        source: wgpu::ShaderSource::Wgsl(include_str!("inject.wgsl").into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("inject layout"),
        entries: &[
            storage(12, false),
            storage(13, false),
            storage(14, false),
            storage(15, false),
            storage(16, false),
            storage(36, true),
        ],
    });
    let pipeline = super::pipeline(device, &shader, uniform_layout, &layout, "inject_fields");
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("inject uniform"),
        size: std::mem::size_of::<InjectUniforms>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let uniform_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("inject uniform group"),
        layout: uniform_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }],
    });
    InjectParts {
        pipeline,
        uniform,
        uniform_group,
        layout,
        source: None,
        slab_cells: (source_bytes / CELL_BYTES).max(1),
        packed: Vec::new(),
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
