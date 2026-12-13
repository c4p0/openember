//! One Jacobi sweep over a pressure field cut into slabs gives the same values
//! as one whole field.
//!
//! The sweep reads the pressure at its six neighbours, so each slab takes the
//! two halo planes from the slabs beside it. This test compares the per-slab
//! path with the whole-grid path inside the same build.

use openember_core::{Grid, SimParams};
use openember_gpu::{GpuSolver, headless};

fn params() -> SimParams {
    SimParams {
        substeps: 1,
        adaptive_substeps: false,
        dt: 1.0 / 60.0,
        pressure_iterations: 4,
        ..SimParams::default()
    }
}

/// The worst difference between two fields, cell for cell.
fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max)
}

#[test]
fn one_jacobi_sweep_over_a_forced_multi_slab_pressure_field_matches_a_whole_field() {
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
    assert_eq!(
        whole.pressure_slabs(),
        1,
        "the whole solver keeps one pressure slab"
    );
    assert!(
        split.pressure_slabs() > 1,
        "the forced limit must split the pressure, got {}",
        split.pressure_slabs()
    );

    // A pressure that turns along z, so a wrong halo shows at every seam.
    let cells = (size * size * size) as usize;
    let mut pressure = vec![0.0f32; cells];
    let mut rhs = vec![0.0f32; cells];
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let index = (x + size * (y + size * z)) as usize;
                let xf = x as f32 / size as f32;
                let yf = y as f32 / size as f32;
                let zf = z as f32 / size as f32;
                pressure[index] = (zf * 17.0).sin() + 0.5 * zf + 0.25 * xf * yf;
                rhs[index] = (zf * 11.0).cos() * 0.1 + 0.05 * xf;
            }
        }
    }
    whole.load_pressure(&rhs, &pressure).expect("upload");
    split.load_pressure(&rhs, &pressure).expect("upload");
    whole.smooth_once(&params()).expect("jacobi");
    split.smooth_once(&params()).expect("jacobi");

    let a = whole.smoothed_pressure_values().expect("read");
    let b = split.smoothed_pressure_values().expect("read");
    let difference = worst(&a, &b);
    println!("jacobi worst cell difference {difference}");
    println!("whole first {:.6} split first {:.6}", a[0], b[0]);

    assert!(difference < 1.0e-5, "the pressure differs by {difference}");
}
