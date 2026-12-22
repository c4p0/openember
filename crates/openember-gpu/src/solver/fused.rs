//! The fused substep: the same step in fewer passes.
//!
//! On a hardware GPU the step is held back by memory traffic, not arithmetic.
//! The slab path copies every advected field back after its pass and reads and
//! writes the velocity in four passes after that. Here a pass reads one set of
//! fields and writes the other, and passes that touch the same cell are one
//! dispatch. The expressions and their order are those of the slab path.
//!
//! It needs every field in one buffer and a device that binds
//! [`STORAGE_BUFFERS`] storage buffers in a stage. Without either, or with
//! sub-grid turbulence on, the solver takes the slab path.

use openember_core::SimParams;

use super::{
    Buffers, GpuSolver, Layouts, Pipelines, WORKGROUP, bind_group, pipeline, storage_layout,
};

/// Storage buffers the widest fused pass binds.
pub const STORAGE_BUFFERS: u32 = 10;

/// One pipeline, its bind groups and its dispatch size.
struct Pass {
    pipeline: wgpu::ComputePipeline,
    uniform: wgpu::BindGroup,
    group: wgpu::BindGroup,
    cells: [u32; 3],
}

impl Pass {
    fn record(&self, pass: &mut wgpu::ComputePass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.uniform, &[]);
        pass.set_bind_group(1, &self.group, &[]);
        pass.dispatch_workgroups(
            self.cells[0].div_ceil(WORKGROUP.0),
            self.cells[1].div_ceil(WORKGROUP.1),
            self.cells[2].div_ceil(WORKGROUP.2),
        );
    }
}

/// The passes of one multigrid level.
struct LevelPasses {
    /// A sweep from zero pressure into field 1.
    first: Pass,
    /// A sweep from field 0 into field 1, and one back.
    sweep: [Pass; 2],
    /// To and from the next coarser level; none on the coarsest.
    coarser: Option<CoarserPasses>,
}

struct CoarserPasses {
    /// From fine pressure field 0, and from field 1.
    restrict: [Pass; 2],
    restrict_source: Pass,
    /// Into fine pressure field 0, and into field 1.
    prolong: [Pass; 2],
    prolong_set: Pass,
}

/// Every pass of the fused substep, with its bind groups made once.
pub(super) struct FusedPasses {
    scalars: Pass,
    /// The age moves between its two fields, one substep each way.
    age: [Pass; 2],
    velocity: Pass,
    curl: Pass,
    stir: Pass,
    divergence: Pass,
    levels: Vec<LevelPasses>,
    gradient: Pass,
}

/// What the passes are built from.
pub(super) struct Parts<'a> {
    pub device: &'a wgpu::Device,
    pub buffers: &'a Buffers,
    pub layouts: &'a Layouts,
    pub pipelines: &'a Pipelines,
    pub shader: &'a wgpu::ShaderModule,
    pub multigrid_shader: &'a wgpu::ShaderModule,
    pub uniform_layout: &'a wgpu::BindGroupLayout,
    pub uniform_group: &'a wgpu::BindGroup,
    pub level_uniforms: &'a [Vec<wgpu::Buffer>],
    pub level_dims: &'a [[u32; 3]],
}

impl FusedPasses {
    /// Builds the passes, or `None` when the grid or the device cannot run them.
    pub(super) fn new(parts: &Parts<'_>) -> Option<Self> {
        let Parts {
            device,
            buffers,
            layouts,
            ..
        } = *parts;
        let whole = buffers.velocity.x.slabs().count == 1
            && parts.level_uniforms.iter().all(|slabs| slabs.len() == 1);
        if !whole || device.limits().max_storage_buffers_per_shader_stage < STORAGE_BUFFERS {
            return None;
        }
        let velocity = &buffers.velocity;
        let scalars = &buffers.scalars;
        let scratch = &buffers.scratch;
        let cells = parts.level_dims[0];
        let make =
            |entry: &str, layout: &wgpu::BindGroupLayout, entries: &[(u32, &super::FieldList)]| {
                let entries: Vec<(u32, &wgpu::Buffer)> = entries
                    .iter()
                    .map(|&(binding, field)| (binding, field.slab(0)))
                    .collect();
                Pass {
                    pipeline: pipeline(device, parts.shader, parts.uniform_layout, layout, entry),
                    uniform: parts.uniform_group.clone(),
                    group: bind_group(device, layout, &entries),
                    cells,
                }
            };
        let age = |from, to| {
            make(
                "advect_age",
                &layouts.advect_age,
                &[
                    (0, &velocity.x),
                    (1, &velocity.y),
                    (2, &velocity.z),
                    (36, &scratch.d),
                    (34, from),
                    (35, to),
                ],
            )
        };
        let velocity_layout = storage_layout(
            device,
            "fused velocity layout",
            &[
                (0, true),
                (1, true),
                (2, true),
                (3, false),
                (4, false),
                (5, false),
                (10, true),
                (11, false),
                (18, true),
            ],
        );
        let curl_layout = storage_layout(
            device,
            "fused curl layout",
            &[(0, true), (1, true), (2, true), (22, false)],
        );
        let stir_layout = storage_layout(
            device,
            "fused stir layout",
            &[
                (0, true),
                (1, true),
                (2, true),
                (3, false),
                (4, false),
                (5, false),
                (23, true),
                (24, true),
                (25, true),
                (37, true),
            ],
        );
        let gradient_layout = storage_layout(
            device,
            "fused gradient layout",
            &[
                (32, true),
                (12, false),
                (13, false),
                (14, false),
                (6, true),
                (7, false),
                (8, true),
                (9, false),
                (10, true),
                (11, false),
            ],
        );
        let level_pipelines = LevelPipelines::new(parts);
        Some(Self {
            scalars: make(
                "advect_scalars",
                &layouts.advect_scalars,
                &[
                    (0, &velocity.x),
                    (1, &velocity.y),
                    (2, &velocity.z),
                    (6, &scalars.density),
                    (7, &scratch.d),
                    (8, &scalars.temperature),
                    (9, &scratch.e),
                ],
            ),
            age: [age(&scalars.age, &scratch.g), age(&scratch.g, &scalars.age)],
            velocity: make(
                "advect_velocity_forces",
                &velocity_layout,
                &[
                    (0, &velocity.x),
                    (1, &velocity.y),
                    (2, &velocity.z),
                    (3, &scratch.a),
                    (4, &scratch.b),
                    (5, &scratch.c),
                    (10, &scalars.fuel),
                    (11, &scratch.f),
                    (18, &scratch.e),
                ],
            ),
            curl: make(
                "curl_magnitude",
                &curl_layout,
                &[
                    (0, &scratch.a),
                    (1, &scratch.b),
                    (2, &scratch.c),
                    (22, &buffers.curl_magnitude),
                ],
            ),
            stir: make(
                "confine_and_stir",
                &stir_layout,
                &[
                    (0, &scratch.a),
                    (1, &scratch.b),
                    (2, &scratch.c),
                    (3, &velocity.x),
                    (4, &velocity.y),
                    (5, &velocity.z),
                    (23, &buffers.noise[0]),
                    (24, &buffers.noise[1]),
                    (25, &buffers.noise[2]),
                    (37, &buffers.curl_magnitude),
                ],
            ),
            divergence: make(
                "divergence_pass",
                &layouts.divergence,
                &[
                    (12, &velocity.x),
                    (13, &velocity.y),
                    (14, &velocity.z),
                    (29, &buffers.levels[0].rhs),
                ],
            ),
            levels: (0..buffers.levels.len())
                .map(|level| level_passes(parts, &level_pipelines, level))
                .collect(),
            gradient: make(
                "gradient_scalars_from",
                &gradient_layout,
                &[
                    (32, &buffers.levels[0].pressure[0]),
                    (12, &velocity.x),
                    (13, &velocity.y),
                    (14, &velocity.z),
                    (6, &scratch.d),
                    (7, &scalars.density),
                    (8, &scratch.e),
                    (9, &scalars.temperature),
                    (10, &scratch.f),
                    (11, &scalars.fuel),
                ],
            ),
        })
    }

    /// Records `count` sweeps from pressure field `from`, or from zero pressure
    /// without one.
    fn smooth(
        &self,
        pass: &mut wgpu::ComputePass<'_>,
        level: usize,
        count: u32,
        from: Option<usize>,
    ) {
        for sweep in 0..count {
            if from.is_none() && sweep == 0 {
                self.levels[level].first.record(pass);
            } else {
                self.levels[level].sweep[(from.unwrap_or(0) + sweep as usize) % 2].record(pass);
            }
        }
    }

    /// Records a V-cycle that starts from zero pressure, as `encode_vcycle`
    /// does on the slab path. The result is in field 0.
    fn vcycle(&self, pass: &mut wgpu::ComputePass<'_>, level: usize, sweeps: u32) {
        let middle = (sweeps % 2) as usize;
        self.smooth(pass, level, sweeps, None);
        if let Some(coarser) = &self.levels[level].coarser {
            coarser.restrict[middle].record(pass);
            self.vcycle(pass, level + 1, sweeps);
            coarser.prolong[middle].record(pass);
        }
        self.smooth(pass, level, sweeps, Some(middle));
    }

    /// Records the projection, as `encode_projection` does on the slab path.
    fn projection(&self, pass: &mut wgpu::ComputePass<'_>, coarse_first: bool, sweeps: u32) {
        match &self.levels[0].coarser {
            Some(coarser) if coarse_first => {
                coarser.restrict_source.record(pass);
                self.vcycle(pass, 1, sweeps);
                coarser.prolong_set.record(pass);
                self.smooth(pass, 0, 2, Some(0));
            }
            _ => self.vcycle(pass, 0, sweeps),
        }
    }
}

/// The multigrid passes that start from zero pressure. Every level shares them.
struct LevelPipelines {
    first: wgpu::ComputePipeline,
    restrict_source: wgpu::ComputePipeline,
    prolong_set: wgpu::ComputePipeline,
}

impl LevelPipelines {
    fn new(parts: &Parts<'_>) -> Self {
        let make = |entry| {
            pipeline(
                parts.device,
                parts.multigrid_shader,
                &parts.layouts.multigrid_uniform,
                &parts.layouts.multigrid,
                entry,
            )
        };
        Self {
            first: make("smooth_from_zero"),
            restrict_source: make("restrict_source"),
            prolong_set: make("prolong_set"),
        }
    }
}

fn level_passes(parts: &Parts<'_>, zero_start: &LevelPipelines, level: usize) -> LevelPasses {
    let layout = &parts.layouts.multigrid;
    let shared = parts.pipelines;
    let make = |pipeline: &wgpu::ComputePipeline,
                coarse: usize,
                buffers: [&super::FieldList; 3],
                cells: [u32; 3]| {
        let uniform = parts.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fused level uniforms"),
            layout: &parts.layouts.multigrid_uniform,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: parts.level_uniforms[level][0].as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: parts.level_uniforms[coarse][0].as_entire_binding(),
                },
            ],
        });
        let [a, b, c] = buffers.map(|field| field.slab(0));
        Pass {
            pipeline: pipeline.clone(),
            uniform,
            group: bind_group(parts.device, layout, &[(0, a), (1, b), (2, c)]),
            cells,
        }
    };
    let fine = &parts.buffers.levels[level];
    let [zero, one] = &fine.pressure;
    let cells = parts.level_dims[level];
    LevelPasses {
        first: make(&zero_start.first, level, [zero, &fine.rhs, one], cells),
        sweep: [
            make(&shared.smooth, level, [zero, &fine.rhs, one], cells),
            make(&shared.smooth, level, [one, &fine.rhs, zero], cells),
        ],
        coarser: parts.buffers.levels.get(level + 1).map(|coarse| {
            let next = level + 1;
            let down = |field| [field, &fine.rhs, &coarse.rhs];
            let up = |field| [&coarse.pressure[0], &coarse.pressure[0], field];
            let coarse_cells = parts.level_dims[next];
            CoarserPasses {
                restrict: [zero, one]
                    .map(|field| make(&shared.restrict, next, down(field), coarse_cells)),
                restrict_source: make(&zero_start.restrict_source, next, down(zero), coarse_cells),
                prolong: [zero, one].map(|field| make(&shared.prolong, next, up(field), cells)),
                prolong_set: make(&zero_start.prolong_set, next, up(zero), cells),
            }
        }),
    }
}

impl GpuSolver {
    /// Chooses between the fused substep and the slab path for the next steps.
    /// Both give the same fields; the tests compare them.
    pub fn set_fused(&mut self, on: bool) {
        self.fused_on = on;
    }

    /// True when a step with these parameters runs the fused substep.
    pub fn runs_fused(&self, p: &SimParams) -> bool {
        self.fused_on && self.fused.is_some() && p.subgrid_strength == 0.0
    }

    /// Records one fused substep. The live fields hold the result, except the
    /// age, which is in its scratch field after an odd number of substeps.
    pub(super) fn encode_fused(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        p: &SimParams,
    ) -> bool {
        if !self.runs_fused(p) {
            return false;
        }
        let Some(fused) = &self.fused else {
            return false;
        };
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("fused substep"),
            timestamp_writes: None,
        });
        fused.scalars.record(&mut pass);
        fused.age[usize::from(self.age_in_scratch)].record(&mut pass);
        fused.velocity.record(&mut pass);
        if p.vorticity != 0.0 || p.confinement != 0.0 {
            fused.curl.record(&mut pass);
        }
        fused.stir.record(&mut pass);
        fused.divergence.record(&mut pass);
        fused.projection(&mut pass, self.coarse_first(), self.sweeps);
        fused.gradient.record(&mut pass);
        drop(pass);
        self.age_in_scratch = !self.age_in_scratch;
        true
    }

    /// Puts the age back into its live field after the last substep.
    pub(super) fn settle_age(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if std::mem::take(&mut self.age_in_scratch) {
            super::copy_same_shape(encoder, &self.buffers.scratch.g, &self.buffers.scalars.age);
        }
    }
}
