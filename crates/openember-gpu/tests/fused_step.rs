//! The fused substep against the slab path, field by field.

use openember_core::{Grid, ProjectionPreset, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, HeadlessGpu, headless};

fn device() -> Option<HeadlessGpu> {
    if openember_gpu::test_support::skip_without_gpu() {
        return None;
    }
    headless().ok()
}

/// A warm ball with a swirl and some fuel, off centre so no axis is symmetric.
fn seeded(size: [u32; 3]) -> (Volume, Vec<f32>) {
    let [nx, ny, nz] = size;
    let mut volume = Volume {
        density: Vec::new(),
        temperature: Vec::new(),
        velocity: Vec::new(),
    };
    let mut fuel = Vec::new();
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let at = [
                    x as f32 / nx as f32 - 0.45,
                    y as f32 / ny as f32 - 0.3,
                    z as f32 / nz as f32 - 0.55,
                ];
                let far = (at[0] * at[0] + at[1] * at[1] + at[2] * at[2]).sqrt();
                let inside = (1.0 - far * 4.0).max(0.0);
                volume.density.push(inside);
                volume.temperature.push(inside * 2.0);
                volume.velocity.push([at[2] * 2.0, inside, -at[0] * 2.0]);
                fuel.push(inside * 0.5);
            }
        }
    }
    (volume, fuel)
}

fn busy() -> SimParams {
    SimParams {
        buoyancy: 2.0,
        vorticity: 0.8,
        confinement: 0.3,
        turbulence: 1.2,
        cooling: 0.4,
        density_dissipation: 0.1,
        velocity_damping: 0.05,
        ignition_temperature: 0.6,
        wind: [0.4, 0.0, -0.2],
        mac_cormack: true,
        substeps: 3,
        adaptive_substeps: false,
        ..SimParams::default()
    }
}

fn read(gpu: &HeadlessGpu, buffer: &wgpu::Buffer, cells: usize) -> Vec<f32> {
    let bytes = cells as u64 * 4;
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(buffer, 0, &staging, 0, bytes);
    gpu.queue.submit(Some(encoder.finish()));
    staging.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let view = staging.slice(..).get_mapped_range().expect("mapped");
    view.as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| f32::from_ne_bytes(*bytes))
        .collect()
}

/// One field compared: the largest gap between the paths, the gap one rounding
/// step in the start makes on the slab path alone, and the largest value.
struct Gap {
    paths: f32,
    rounding: f32,
    largest: f32,
}

/// Runs both paths and compares every field.
fn gaps(gpu: &HeadlessGpu, size: [u32; 3], params: &SimParams, steps: u32) -> [Gap; 5] {
    let grid = Grid {
        size,
        cell_size: 2.0 / size[1] as f32,
    };
    let cells = grid.cell_count();
    let run = |fused: bool, nudge: f32| {
        let mut solver =
            GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
        solver.set_fused(fused);
        assert_eq!(solver.runs_fused(params), fused, "the wrong path runs");
        let (mut volume, fuel) = seeded(size);
        for velocity in &mut volume.velocity {
            velocity[0] *= nudge;
        }
        solver.load_volume(&volume).expect("load");
        solver.upload_fuel(&fuel).expect("fuel");
        for _ in 0..steps {
            solver.step_device(params).expect("step");
        }
        let volume = solver.read_volume().expect("read");
        [
            volume.density,
            volume.temperature,
            volume.velocity.concat(),
            solver.read_fuel().expect("fuel"),
            read(gpu, solver.age_buffer(), cells),
        ]
    };
    let (fused, plain) = (run(true, 1.0), run(false, 1.0));
    let nudged = run(false, 1.0 + f32::EPSILON);
    std::array::from_fn(|field| {
        let largest = plain[field].iter().fold(0.0f32, |top, v| top.max(v.abs()));
        let gap = |other: &[Vec<f32>; 5]| {
            let pairs = other[field].iter().zip(&plain[field]);
            pairs.fold(0.0f32, |top, (a, b)| top.max((a - b).abs()))
        };
        assert!(
            plain[field]
                .iter()
                .chain(&fused[field])
                .all(|v| v.is_finite())
        );
        Gap {
            paths: gap(&fused),
            rounding: gap(&nudged),
            largest,
        }
    })
}

/// The expressions are the same, but a driver may round a fused pass another
/// way. Confinement divides by a curl gradient that is nearly zero in still
/// parts, so there one rounding step grows; the limit follows what it does to
/// the slab path itself.
fn check(label: &str, gaps: [Gap; 5]) {
    for (name, gap) in ["density", "temperature", "velocity", "fuel", "age"]
        .iter()
        .zip(gaps)
    {
        let Gap {
            paths,
            rounding,
            largest,
        } = gap;
        println!("{label}: {name} gap {paths:e}, rounding {rounding:e}, largest {largest}");
        assert!(
            largest > 0.0,
            "{label}: {name} is empty, so it proves nothing"
        );
        assert!(
            paths <= (largest * 1.0e-5).max(rounding * 2.0),
            "{label}: {name} differs by {paths}"
        );
    }
}

#[test]
fn the_fused_step_gives_the_fields_of_the_slab_path() {
    let Some(gpu) = device() else { return };
    let limit = gpu.device.limits().max_storage_buffers_per_shader_stage;
    if limit < 10 {
        println!("SKIP: the device binds {limit} storage buffers");
        return;
    }
    let busy = busy();
    // Three substeps leave the age in its scratch field unless it is put back.
    check("busy", gaps(&gpu, [32, 32, 32], &busy, 4));
    check("odd sides", gaps(&gpu, [29, 41, 22], &busy, 4));
    let open = SimParams {
        open_sides: true,
        wind: [1.4, 0.0, -0.6],
        ..busy
    };
    check("open sides", gaps(&gpu, [32, 32, 32], &open, 4));
    check("open odd sides", gaps(&gpu, [29, 41, 22], &open, 4));
    let linear = SimParams {
        mac_cormack: false,
        projection_relax: 0.8,
        ..busy
    };
    check("linear and relaxed", gaps(&gpu, [32, 32, 32], &linear, 4));
    let presets = [ProjectionPreset::Draft, ProjectionPreset::High];
    for preset in presets {
        let mut params = busy;
        preset.apply(&mut params);
        let label = format!("{preset:?} projection");
        check(&label, gaps(&gpu, [32, 32, 32], &params, 4));
    }
    let calm = SimParams {
        vorticity: 0.0,
        confinement: 0.0,
        turbulence: 0.0,
        substeps: 2,
        ..busy
    };
    check("no curl and no noise", gaps(&gpu, [32, 32, 32], &calm, 4));
    // Without noise the slab path clamps the walls in a pass of its own.
    let calm = SimParams {
        open_sides: true,
        ..calm
    };
    check("open and calm", gaps(&gpu, [32, 32, 32], &calm, 4));
}

/// Sides of 256 and more solve the coarse levels first.
#[test]
fn the_fused_step_gives_the_same_fields_with_the_coarse_levels_first() {
    let Some(gpu) = device() else { return };
    if gpu.device.limits().max_storage_buffers_per_shader_stage < 10 {
        return;
    }
    check("256", gaps(&gpu, [256, 256, 256], &busy(), 1));
    let open = SimParams {
        open_sides: true,
        ..busy()
    };
    check("256 open", gaps(&gpu, [256, 256, 256], &open, 1));
}

#[test]
fn settings_the_fused_step_does_not_cover_take_the_slab_path() {
    let Some(gpu) = device() else { return };
    let grid = Grid {
        size: [16; 3],
        cell_size: 0.1,
    };
    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    let subgrid = SimParams {
        subgrid_strength: 0.5,
        ..busy()
    };
    assert!(!solver.runs_fused(&subgrid));
    let mut volume = seeded(grid.size).0;
    solver.step(&mut volume, &subgrid).expect("step");
    assert!(volume.density.iter().sum::<f32>() > 0.0);
}
