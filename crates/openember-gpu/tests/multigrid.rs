//! A two-grid step: the main grid and a half-resolution grid with its own cell
//! size and time step. The half grid keeps its own cells and stays finite.

use openember_core::{Grid, GridRole, GridSpec, SimParams};

#[test]
fn the_cost_of_two_extra_grids_is_measured() {
    // Not a check of the numbers, only a figure for the release notes: the same
    // run with one grid, then with the main grid and two extra grids.
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let Some(gpu) = openember_gpu::headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let main = Grid {
        size: [64, 64, 64],
        cell_size: 0.02,
    };
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 8,
        ..SimParams::default()
    };
    let mut solver =
        openember_gpu::GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), main).expect("main");
    // Two warm steps before each timing, so pipeline setup is not counted.
    for _ in 0..2 {
        solver.step_device(&params).expect("warm step");
    }
    let warm = std::time::Instant::now();
    for _ in 0..5 {
        solver.step_device(&params).expect("step");
    }
    let one_grid = warm.elapsed().as_secs_f32() / 5.0 * 1000.0;
    let mut extras: Vec<(openember_gpu::GpuSolver, SimParams)> = Vec::new();
    for divisor in [2u32, 4] {
        let spec = GridSpec::new(GridRole::Density, divisor);
        let grid = spec.grid(main);
        let solver = openember_gpu::GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid)
            .expect("extra");
        extras.push((
            solver,
            SimParams {
                dt: spec.dt(params.dt),
                ..params
            },
        ));
    }
    for _ in 0..2 {
        solver.step_device(&params).expect("warm main step");
        for (extra, extra_params) in &mut extras {
            extra.step_device(extra_params).expect("warm extra step");
        }
    }
    let both = std::time::Instant::now();
    for _ in 0..5 {
        solver.step_device(&params).expect("main step");
        for (extra, extra_params) in &mut extras {
            extra.step_device(extra_params).expect("extra step");
        }
    }
    let all = both.elapsed().as_secs_f32() / 5.0 * 1000.0;
    println!("one grid {one_grid:.2} ms, main plus half and quarter {all:.2} ms");
    assert!(all >= 0.0);
}

#[test]
fn a_half_grid_steps_by_itself_with_its_own_cell_size() {
    if openember_gpu::test_support::skip_without_gpu() {
        return;
    }
    let Some(gpu) = openember_gpu::headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let main = Grid {
        size: [32, 32, 32],
        cell_size: 0.05,
    };
    let spec = GridSpec::new(GridRole::Density, 2);
    let half = spec.grid(main);
    // The two grids differ in the two ways the step relies on.
    assert_eq!(half.size, [16, 16, 16]);
    assert!((half.cell_size - 0.1).abs() < 1.0e-6);

    let mut main_solver =
        openember_gpu::GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), main).expect("main");
    let mut half_solver =
        openember_gpu::GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), half).expect("half");
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        ..SimParams::default()
    };
    // The coarse grid takes a longer step, so the CFL number holds.
    let half_params = SimParams {
        dt: spec.dt(params.dt),
        ..params
    };
    for _ in 0..6 {
        main_solver.step_device(&params).expect("main step");
        half_solver.step_device(&half_params).expect("half step");
    }
    let main_volume = main_solver.read_volume().expect("main volume");
    let half_volume = half_solver.read_volume().expect("half volume");
    assert_eq!(main_volume.density.len(), 32 * 32 * 32);
    assert_eq!(half_volume.density.len(), 16 * 16 * 16);
    for (name, values) in [
        ("main density", &main_volume.density),
        ("half density", &half_volume.density),
        ("half temperature", &half_volume.temperature),
    ] {
        assert!(
            values.iter().all(|value| value.is_finite()),
            "{name} holds a value that is not finite"
        );
    }
    let half_sum: f32 = half_volume.density.iter().sum();
    assert!(half_sum.is_finite(), "the half grid sum is finite");
}
