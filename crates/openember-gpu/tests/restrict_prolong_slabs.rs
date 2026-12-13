//! One restriction and one prolongation over a forced multi-slab grid give the
//! same fine pressure as the same passes over one whole grid.
//!
//! The coarse level is a different grid from the fine one, so it has slabs of
//! its own. A coarse slab holds the coarse planes of one fine slab, and the
//! interpolation reads the coarse planes either side of it, so this test needs
//! the fine level and the level below it to be split.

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
fn one_restriction_and_prolongation_over_a_forced_multi_slab_grid_match_a_whole_grid() {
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
    // Eight planes a slab at 64 KB, so the fine level has four slabs and each
    // level below it has slabs of half the depth.
    let mut split =
        GpuSolver::with_field_limit(gpu.device.clone(), gpu.queue.clone(), grid, 64 * 1024)
            .expect("split solver");
    assert_eq!(whole.field_slabs(), 1, "the whole solver keeps one slab");
    assert!(
        split.field_slabs() > 1,
        "the forced limit must split the fields, got {}",
        split.field_slabs()
    );
    assert_eq!(
        whole.level_pressure_slabs(1),
        1,
        "the whole solver keeps one coarse slab"
    );
    assert!(
        split.level_pressure_slabs(1) > 1,
        "the coarse level must be split too, got {}",
        split.level_pressure_slabs(1)
    );

    // A pressure and a right-hand side that turn along z, so a wrong coarse
    // plane shows at every seam.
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
                pressure[index] = (zf * 13.0).sin() + 0.35 * zf + 0.2 * xf * yf;
                rhs[index] = (zf * 7.0).cos() * 0.1 + 0.03 * yf;
            }
        }
    }
    whole.load_pressure(&rhs, &pressure).expect("upload");
    split.load_pressure(&rhs, &pressure).expect("upload");
    whole.restrict_prolong_once(&params()).expect("restrict");
    split.restrict_prolong_once(&params()).expect("restrict");

    let a = whole.pressure().expect("read");
    let b = split.pressure().expect("read");
    let difference = worst(&a, &b);
    println!("restrict and prolong worst cell difference {difference}");
    println!("whole first {:.6} split first {:.6}", a[0], b[0]);

    assert!(difference < 1.0e-5, "the pressure differs by {difference}");
}
