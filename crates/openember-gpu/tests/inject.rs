//! Numbers from the injection pass.
//!
//! Every test asks for a headless device. When none is present it prints
//! `SKIP` and returns, the same rule as `tests/gpu.rs`.

mod common;

use common::{SIZE, empty, grid, has_gpu, index, params, seeded};
use openember_gpu::{FieldSource, GpuSolver, headless};

/// A solver whose buffers are still all zero.
fn blank() -> Result<GpuSolver, String> {
    let gpu = headless().map_err(|error| error.to_string())?;
    GpuSolver::new(gpu.device, gpu.queue, grid()).map_err(|error| error.to_string())
}

fn bits(volume: &openember_core::Volume) -> Vec<u32> {
    let mut out = Vec::with_capacity(volume.density.len() * 5);
    for (d, t) in volume.density.iter().zip(&volume.temperature) {
        out.push(d.to_bits());
        out.push(t.to_bits());
    }
    for v in &volume.velocity {
        out.push(v[0].to_bits());
        out.push(v[1].to_bits());
        out.push(v[2].to_bits());
    }
    out
}

#[test]
fn an_empty_injection_matches_the_old_path() {
    if !has_gpu() {
        return;
    }
    let mut first = seeded(&empty()).expect("seeded solver");
    first
        .inject_fields(&FieldSource {
            min: [0, 0, 0],
            size: [0, 0, 0],
            density: &[],
            temperature: &[],
            velocity: &[],
            weight: &[],
        })
        .expect("empty injection");
    first.step_device(&params()).expect("step");
    let with_injection = first.read_volume().expect("read first");

    let mut second = seeded(&empty()).expect("second seeded solver");
    second.step_device(&params()).expect("step");
    let plain = second.read_volume().expect("read second");

    assert_eq!(
        bits(&with_injection),
        bits(&plain),
        "an empty injection changed the numbers"
    );
}

#[test]
fn density_and_temperature_reach_the_target() {
    if !has_gpu() {
        return;
    }
    let mut solver = blank().expect("solver");
    let size = [4u32, 4, 4];
    let cells = (size[0] * size[1] * size[2]) as usize;
    let min = [14u32, 14, 14];
    solver
        .inject_fields(&FieldSource {
            min,
            size,
            density: &vec![0.5; cells],
            temperature: &vec![0.25; cells],
            velocity: &vec![[0.0; 3]; cells],
            weight: &vec![1.0; cells],
        })
        .expect("inject");
    let volume = solver.read_volume().expect("read");

    let inside = index(min[0] + 1, min[1] + 1, min[2] + 1);
    assert!(
        (volume.density[inside] - 0.5).abs() < 1e-6,
        "density {}",
        volume.density[inside]
    );
    assert!(
        (volume.temperature[inside] - 0.25).abs() < 1e-6,
        "temperature {}",
        volume.temperature[inside]
    );
    let outside = index(4, 4, 4);
    assert_eq!(volume.density[outside], 0.0, "leaked density");
    assert_eq!(volume.temperature[outside], 0.0, "leaked temperature");
}

#[test]
fn velocity_reaches_the_target() {
    if !has_gpu() {
        return;
    }
    let mut solver = blank().expect("solver");
    let size = [6u32, 6, 6];
    let cells = (size[0] * size[1] * size[2]) as usize;
    let min = [13u32, 13, 13];
    solver
        .inject_fields(&FieldSource {
            min,
            size,
            density: &vec![0.0; cells],
            temperature: &vec![0.0; cells],
            velocity: &vec![[2.0, 0.0, 0.0]; cells],
            weight: &vec![1.0; cells],
        })
        .expect("inject");
    let volume = solver.read_volume().expect("read");

    let mut total = 0.0;
    let mut count = 0.0;
    for z in min[2]..min[2] + size[2] {
        for y in min[1]..min[1] + size[1] {
            for x in min[0]..min[0] + size[0] {
                let v = volume.velocity[index(x, y, z)];
                total += (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                count += 1.0;
            }
        }
    }
    let mean = total / count;
    assert!((mean - 2.0).abs() < 1.0e-3, "mean speed {mean}");
    assert_eq!(volume.velocity[index(0, 0, 0)], [0.0; 3], "leaked velocity");
    assert_eq!(
        volume.velocity[index(SIZE - 1, SIZE - 1, SIZE - 1)],
        [0.0; 3],
        "leaked velocity"
    );
}
