//! Two solvers, one wind: at frame 60 the plumes have moved apart.
//!
//! The forces a solver gets are its own list, so a wind that is wired to the
//! second Simulation node bends only the second plume. This test steps two
//! solvers from the same seeded plume and gives the wind to one of them.

mod common;

use common::{CELL, SIZE, has_gpu, index, wind};
use openember_core::{Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

fn grid() -> Grid {
    Grid {
        size: [SIZE, SIZE, SIZE],
        cell_size: CELL,
    }
}

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 0.0,
        vorticity: 0.0,
        cooling: 0.0,
        ambient_temperature: 0.0,
        density_dissipation: 0.0,
        velocity_damping: 0.0,
        ignition_temperature: 1.0e9,
        turbulence: 0.0,
        confinement: 0.0,
        pressure_iterations: 8,
        gravity: [0.0; 3],
        wind: [0.0; 3],
        dt: 1.0 / 60.0,
        ..SimParams::default()
    }
}

/// A puff that rises: density at the box floor with upward velocity.
fn plume() -> Volume {
    let cells = (SIZE * SIZE * SIZE) as usize;
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for y in 2..9u32 {
        for z in 13..19u32 {
            for x in 13..19u32 {
                let i = index(x, y, z);
                volume.density[i] = 1.0;
                volume.velocity[i] = [0.0, 1.5, 0.0];
            }
        }
    }
    volume
}

/// Density-weighted centre of the smoke in x, over the whole box.
fn centre_x(volume: &Volume) -> f32 {
    let mut weight = 0.0;
    let mut sum = 0.0;
    for z in 0..SIZE {
        for y in 0..SIZE {
            for x in 0..SIZE {
                let density = volume.density[index(x, y, z)].max(0.0);
                weight += density;
                sum += density * x as f32;
            }
        }
    }
    if weight <= 0.0 { -1.0 } else { sum / weight }
}

#[test]
fn a_wind_on_one_solver_gives_two_plumes_that_differ_at_frame_60() {
    if !has_gpu() {
        return;
    }
    let gpu = headless().expect("a headless device");
    let mut still =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid()).expect("the first solver");
    let mut windy = GpuSolver::new(gpu.device, gpu.queue, grid()).expect("the second solver");
    let mut left = plume();
    let mut right = plume();
    still.step(&mut left, &params()).expect("first seed step");
    windy.step(&mut right, &params()).expect("second seed step");
    // The wind pushes +x, and only the second solver gets it.
    let push = wind([1.0, 0.0, 0.0], 0.9, 4 | 8 | 16);
    for _ in 0..60 {
        still.step_with_forces(&params(), &[]).expect("still step");
        windy
            .step_with_forces(&params(), std::slice::from_ref(&push))
            .expect("windy step");
    }
    let straight = still.read_volume().expect("first read back");
    let bent = windy.read_volume().expect("second read back");
    let straight_x = centre_x(&straight);
    let bent_x = centre_x(&bent);
    assert!(straight_x > 0.0, "the first plume has no smoke");
    assert!(bent_x > 0.0, "the second plume has no smoke");
    assert!(
        bent_x > straight_x + 1.0,
        "the wind did not bend the second plume: straight {straight_x}, bent {bent_x}"
    );
    // The smoke also sits in different columns, not just a shifted centre.
    let mut differ = 0;
    for i in 0..straight.density.len() {
        if (straight.density[i] - bent.density[i]).abs() > 0.05 {
            differ += 1;
        }
    }
    assert!(
        differ > 20,
        "the two plumes are the same: {differ} cells differ"
    );
}
