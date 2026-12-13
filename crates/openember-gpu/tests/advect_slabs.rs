//! Advection over a field cut into slabs gives the same field as one buffer.
//!
//! The pass runs once a slab, with its own uniform, its own bind groups and the
//! two halo planes it reads across a seam. These tests compare that path with
//! the whole-grid path inside the same build.

use openember_core::{Grid, SimParams, Volume};
use openember_gpu::{GpuSolver, headless};

/// A seeded box, the same one the slab address tests use.
fn seeded(size: u32) -> Volume {
    let cells = (size * size * size) as usize;
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let index = (x + size * (y + size * z)) as usize;
                let inside = (8..24).contains(&x) && (8..24).contains(&y) && (4..20).contains(&z);
                if inside {
                    volume.density[index] = 0.6;
                    volume.temperature[index] = 0.5;
                    volume.velocity[index] = [0.05, 0.02, 0.06];
                }
            }
        }
    }
    volume
}

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        ..SimParams::default()
    }
}

fn sums(volume: &Volume) -> (f32, f32) {
    let density = volume.density.iter().sum();
    let velocity = volume.velocity.iter().map(|v| v[0] + v[1] + v[2]).sum();
    (density, velocity)
}

#[test]
fn advection_over_a_forced_multi_slab_field_matches_a_whole_field() {
    if std::env::var("OPENEMBER_SKIP_GPU").is_ok() {
        println!("SKIP: no GPU asked for");
        return;
    }
    let Some(gpu) = headless().ok() else {
        println!("SKIP: no GPU");
        return;
    };
    let size = 32u32;
    let grid = Grid {
        size: [size, size, size],
        cell_size: 0.05,
    };
    let mut whole =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("one slab solver");
    // Four planes a slab: eight slabs across a 32 plane grid.
    let mut split =
        GpuSolver::with_field_limit(gpu.device.clone(), gpu.queue.clone(), grid, 16 * 1024)
            .expect("split solver");
    assert_eq!(whole.field_slabs(), 1, "the whole solver keeps one slab");
    assert!(
        split.field_slabs() > 1,
        "the forced limit must split the fields, got {}",
        split.field_slabs()
    );
    let volume = seeded(size);
    whole.load_volume(&volume).expect("upload");
    split.load_volume(&volume).expect("upload");
    whole.advect_once(&params()).expect("advect");
    split.advect_once(&params()).expect("advect");
    let a = whole.read_volume().expect("read");
    let b = split.read_volume().expect("read");
    let (density_a, velocity_a) = sums(&a);
    let (density_b, velocity_b) = sums(&b);
    println!("whole: density {density_a} velocity {velocity_a}");
    println!("split: density {density_b} velocity {velocity_b}");
    assert!(
        (density_a - density_b).abs() < 1.0e-4,
        "the density sums differ: {density_a} against {density_b}"
    );
    assert!(
        (velocity_a - velocity_b).abs() < 1.0e-3,
        "the velocity sums differ: {velocity_a} against {velocity_b}"
    );
    let mut worst = 0.0f32;
    for (x, y) in a.density.iter().zip(&b.density) {
        worst = worst.max((x - y).abs());
    }
    assert!(worst < 1.0e-5, "the cells differ by {worst}");
}
