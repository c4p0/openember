//! The force pass and the vorticity confinement pass over a forced multi-slab
//! grid give the same velocity as the same passes over one whole field.
//!
//! The confinement pass takes the curl magnitude at its six neighbours, so it
//! reads the halo planes a slab takes from the slabs beside it. This test
//! compares the per-slab path with the whole-grid path inside the same build.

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
        buoyancy: 1.0,
        vorticity: 2.5,
        confinement: 1.5,
        ..SimParams::default()
    }
}

/// The worst difference between two velocity fields, cell for cell.
fn worst(a: &[[f32; 3]], b: &[[f32; 3]]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| {
            (x[0] - y[0])
                .abs()
                .max((x[1] - y[1]).abs())
                .max((x[2] - y[2]).abs())
        })
        .fold(0.0f32, f32::max)
}

#[test]
fn forces_and_vorticity_over_a_forced_multi_slab_grid_match_a_whole_grid() {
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
    // Two planes a slab, so the fields cross sixteen slabs and the curl halo
    // planes at every seam matter.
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
    let before = volume.velocity.clone();
    whole.load_volume(&volume).expect("upload");
    split.load_volume(&volume).expect("upload");
    whole.forces_vorticity_once(&params()).expect("forces");
    split.forces_vorticity_once(&params()).expect("forces");

    let a = whole.read_volume().expect("read").velocity;
    let b = split.read_volume().expect("read").velocity;
    let moved = worst(&a, &before);
    let difference = worst(&a, &b);
    println!("forces and vorticity moved the velocity by {moved}");
    println!("forces and vorticity worst cell difference {difference}");
    println!("whole first {:?} split first {:?}", a[0], b[0]);

    assert!(moved > 1.0e-6, "the passes must change the velocity");
    assert!(difference < 1.0e-5, "the velocity differs by {difference}");
}
