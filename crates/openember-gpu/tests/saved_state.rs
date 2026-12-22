//! A saved state gives the same run as the one it was taken from.

use openember_core::{Grid, SimParams};
use openember_gpu::{GpuSolver, headless};

fn solver(size: [u32; 3], field_limit: Option<u64>) -> Option<GpuSolver> {
    if std::env::var("OPENEMBER_GPU_TESTS").as_deref() != Ok("1") {
        eprintln!("skipped: set OPENEMBER_GPU_TESTS=1 to run on a device");
        return None;
    }
    let gpu = headless().expect("a device");
    let grid = Grid {
        size,
        cell_size: 2.16 / size[0] as f32,
    };
    Some(
        match field_limit {
            Some(limit) => GpuSolver::with_field_limit(gpu.device, gpu.queue, grid, limit),
            None => GpuSolver::new(gpu.device, gpu.queue, grid),
        }
        .expect("a solver"),
    )
}

fn run(solver: &mut GpuSolver, frames: u32) {
    let params = SimParams {
        turbulence: 0.6,
        ..SimParams::default()
    };
    for _ in 0..frames {
        solver.inject_plume(&params, 0.4);
        solver.step_device(&params).expect("a step");
    }
}

/// Bits of every field a caller can read.
fn bits(solver: &GpuSolver) -> Vec<u32> {
    let volume = solver.read_volume().expect("a volume");
    let fuel = solver.read_fuel().expect("the fuel");
    volume
        .density
        .iter()
        .chain(&volume.temperature)
        .chain(volume.velocity.iter().flatten())
        .chain(&fuel)
        .map(|value| value.to_bits())
        .collect()
}

fn goes_back(size: [u32; 3], field_limit: Option<u64>) {
    let Some(mut solver) = solver(size, field_limit) else {
        return;
    };
    run(&mut solver, 5);
    let saved = solver.save_state().expect("a state");
    assert_eq!(saved.bytes(), solver.state_bytes());
    let there = bits(&solver);
    run(&mut solver, 4);
    let onward = bits(&solver);
    assert_ne!(there, onward);

    solver.restore_state(&saved).expect("the state again");
    assert!(bits(&solver) == there, "the fields came back changed");
    run(&mut solver, 4);
    assert!(bits(&solver) == onward, "the run went another way");
}

#[test]
fn a_restored_run_repeats_bit_for_bit() {
    goes_back([40, 48, 32], None);
}

#[test]
fn a_restored_run_repeats_when_the_fields_are_cut() {
    let limit = 32 * 32 * 4 * 12;
    if let Some(solver) = solver([32, 32, 32], Some(limit)) {
        assert!(solver.field_slabs() > 1);
    }
    goes_back([32, 32, 32], Some(limit));
}

#[test]
fn a_state_of_another_grid_is_refused() {
    let (Some(small), Some(mut large)) = (solver([16; 3], None), solver([32; 3], None)) else {
        return;
    };
    let saved = small.save_state().expect("a state");
    assert!(large.restore_state(&saved).is_err());
}
