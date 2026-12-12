//! Numbers from the collider pass: solid cells lose everything, one-way
//! colliders only stop the flow that enters.
//!
//! Every test asks for a headless device. When none is present the test prints
//! `SKIP` and returns, the same rule as `tests/gpu.rs`.

mod common;

use common::{SIZE, empty, grid, has_gpu, index, params};
use openember_core::{SimError, Solver, Volume};
use openember_gpu::{ColliderField, FieldSource, GpuSolver, headless};

fn cells() -> usize {
    (SIZE * SIZE * SIZE) as usize
}

/// A fresh solver with `volume` pushed to the device and one step taken, so the
/// state lives on the device like it does in the app.
fn device(volume: &Volume) -> GpuSolver {
    let gpu = headless().expect("device");
    let mut solver = GpuSolver::new(gpu.device, gpu.queue, grid()).expect("solver");
    let mut copy = volume.clone();
    solver.step(&mut copy, &params()).expect("seed step");
    solver
}

/// A mask with a solid block from `low` to `high` cells on every axis.
fn block(low: u32, high: u32) -> Vec<f32> {
    let mut mask = vec![0.0; cells()];
    for z in low..high {
        for y in low..high {
            for x in low..high {
                mask[index(x, y, z)] = 1.0;
            }
        }
    }
    mask
}

/// A mask with a solid slab in x, full height and depth.
fn slab(low: u32, high: u32) -> Vec<f32> {
    let mut mask = vec![0.0; cells()];
    for z in 0..SIZE {
        for y in 0..SIZE {
            for x in low..high {
                mask[index(x, y, z)] = 1.0;
            }
        }
    }
    mask
}

#[test]
fn a_solid_cell_loses_everything() {
    if !has_gpu() {
        return;
    }
    let mut volume = empty();
    volume.density = vec![1.0; cells()];
    volume.temperature = vec![0.7; cells()];
    let mut solver = device(&volume);
    let mask = block(13, 19);
    solver
        .apply_colliders(&[ColliderField {
            solid: &mask,
            one_way: None,
            bounce: 0.0,
            friction: 1.0,
            kill_on_contact: false,
            gravity: 0.0,
        }])
        .expect("colliders");
    let volume = solver.read_volume().expect("read");
    for (x, y, z) in [(13, 13, 13), (16, 16, 16), (18, 18, 18)] {
        let i = index(x, y, z);
        assert_eq!(volume.density[i], 0.0, "density at {x},{y},{z}");
        assert_eq!(volume.temperature[i], 0.0, "temperature at {x},{y},{z}");
        assert_eq!(volume.velocity[i], [0.0; 3], "velocity at {x},{y},{z}");
    }
    let outside = index(20, 20, 20);
    assert!(volume.density[outside] > 0.0, "the free cells keep smoke");
}

#[test]
fn one_way_stops_the_flow_that_enters() {
    if !has_gpu() {
        return;
    }
    let mask = slab(14, 18);
    for (start, stays) in [([2.0, 0.0, 0.0], false), ([-2.0, 0.0, 0.0], true)] {
        let mut volume = empty();
        volume.velocity = vec![start; cells()];
        let mut solver = device(&volume);
        let i = index(16, 16, 16);
        let before = solver.read_volume().expect("read").velocity[i][0];
        solver
            .apply_colliders(&[ColliderField {
                solid: &mask,
                one_way: Some([1.0, 0.0, 0.0]),
                bounce: 0.0,
                friction: 1.0,
                kill_on_contact: false,
                gravity: 0.0,
            }])
            .expect("colliders");
        let after = solver.read_volume().expect("read").velocity[i][0];
        if stays {
            assert!(
                (after - before).abs() < 1.0e-6,
                "flow the other way changed: {before} -> {after}"
            );
            assert!(after < -1.0, "the flow should still leave: {after}");
        } else {
            assert_eq!(after, 0.0, "flow into the wall was not stopped");
        }
    }
}

#[test]
fn an_empty_collider_list_changes_nothing() {
    if !has_gpu() {
        return;
    }
    let mut volume = empty();
    volume.density = vec![0.4; cells()];
    volume.velocity = vec![[0.3, 0.1, 0.2]; cells()];
    let mut solver = device(&volume);
    let before = solver.read_volume().expect("read");
    solver.apply_colliders(&[]).expect("colliders");
    let after = solver.read_volume().expect("read");
    let bits = |values: &[f32]| values.iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
    assert_eq!(bits(&before.density), bits(&after.density));
    assert_eq!(bits(&before.temperature), bits(&after.temperature));
    for (a, b) in before.velocity.iter().zip(after.velocity.iter()) {
        assert_eq!(bits(a), bits(b));
    }
}

#[test]
fn a_wrong_mask_length_is_an_error() {
    if !has_gpu() {
        return;
    }
    let mut solver = device(&empty());
    let short = vec![0.0; 1];
    let error = solver
        .apply_colliders(&[ColliderField {
            solid: &short,
            one_way: None,
            bounce: 0.0,
            friction: 1.0,
            kill_on_contact: false,
            gravity: 0.0,
        }])
        .expect_err("a short mask is an error");
    assert!(
        matches!(error, SimError::DimensionMismatch { expected, found } if expected == cells() && found == 1),
        "{error:?}"
    );
}

#[test]
fn colliders_keep_smoke_out_over_steps() {
    if !has_gpu() {
        return;
    }
    let mut solver = device(&empty());
    let mask = slab(15, 17);
    let size = [4u32, 8, 8];
    let box_cells = (size[0] * size[1] * size[2]) as usize;
    let density = vec![1.0; box_cells];
    let temperature = vec![0.0; box_cells];
    let velocity = vec![[2.0, 0.0, 0.0]; box_cells];
    let weight = vec![1.0; box_cells];
    let source = FieldSource {
        min: [8, 12, 12],
        size,
        density: &density,
        temperature: &temperature,
        velocity: &velocity,
        weight: &weight,
    };
    for _ in 0..20 {
        solver.inject_fields(&source).expect("inject");
        solver
            .apply_colliders(&[ColliderField {
                solid: &mask,
                one_way: None,
                bounce: 0.0,
                friction: 1.0,
                kill_on_contact: false,
                gravity: 0.0,
            }])
            .expect("colliders");
        solver
            .step_with_forces(&params(), &[])
            .expect("step with forces");
    }
    solver
        .apply_colliders(&[ColliderField {
            solid: &mask,
            one_way: None,
            bounce: 0.0,
            friction: 1.0,
            kill_on_contact: false,
            gravity: 0.0,
        }])
        .expect("colliders");
    let volume = solver.read_volume().expect("read");
    let inside = index(16, 16, 16);
    assert!(
        volume.density[inside] < 1.0e-6,
        "smoke inside the slab: {}",
        volume.density[inside]
    );
    let near = index(14, 16, 16);
    assert!(
        volume.density[near] > 1.0e-3,
        "no smoke reached the slab: {}",
        volume.density[near]
    );
}
