//! One force as the app sends it, and the pass that applies it.
//!
//! The pass is additive: [`GpuSolver::step_with_forces`] mirrors
//! [`GpuSolver::step_device`] and adds one dispatch per force per substep
//! before the substep runs. An empty force list gives the same numbers as
//! `step_device`. The plumbing lives in `force_layout.rs`.

use bytemuck::{Pod, Zeroable};

use super::force_layout::ForceParts;
use super::{ScalarBuffers, VelocityBuffers};

/// One force for one frame.
///
/// `kind` is 0 noise, 1 wind, 2 vortex, 3 point and 4 directional. `mask` uses
/// bit 1 density, bit 2 temperature, bit 4 velocity x, bit 8 velocity y and
/// bit 16 velocity z. `dt` and `cell` are filled in by the solver.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct ForceSpec {
    /// 0 noise, 1 wind, 2 vortex, 3 point, 4 directional.
    pub kind: u32,
    /// Channel bits, see the type doc.
    pub mask: u32,
    /// Noise octaves, 1 to 4.
    pub octaves: u32,
    /// 1 pulls towards the centre, for a point force.
    pub attract: u32,
    /// Strength: metres per second squared for wind and directional.
    pub strength: f32,
    /// Noise scale in metres.
    pub scale: f32,
    /// Noise animation speed.
    pub speed: f32,
    /// Falloff radius in metres.
    pub radius: f32,
    /// Centre in metres; `w` is unused.
    pub centre: [f32; 4],
    /// Wind direction or vortex axis; `w` is unused.
    pub axis: [f32; 4],
    /// Noise seed.
    pub seed: u32,
    /// Seconds since the run started.
    pub time: f32,
    /// Substeps per frame; filled by the solver.
    pub dt: f32,
    /// Cell size in metres; filled by the solver.
    pub cell: f32,
}

/// The force pipeline, its uniform slots and its two storage groups.
pub(crate) struct ForcePass {
    pub(crate) parts: ForceParts,
}

impl ForcePass {
    /// Builds the pipeline once per solver.
    pub(crate) fn new(
        device: &wgpu::Device,
        velocity: &[VelocityBuffers; 2],
        scalars: &[ScalarBuffers; 2],
        density_view: &wgpu::TextureView,
        temperature_view: &wgpu::TextureView,
        uniform_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            parts: super::force_layout::build(
                device,
                velocity,
                scalars,
                density_view,
                temperature_view,
                uniform_layout,
            ),
        }
    }
}
