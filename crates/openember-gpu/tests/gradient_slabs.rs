//! The pressure gradient and the velocity subtract over a field cut into slabs
//! give the same velocity as one whole field.
//!
//! The pass reads the pressure at its six neighbours, so each slab takes the
//! two halo planes from the slabs beside it. This test compares the per-slab
//! path with the whole-grid path inside the same build.

use openember_core::{Grid, SimParams, Volume};
use openember_gpu::{GpuSolver, headless};

/// A seeded box, the same one the advection slab test uses.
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

/// The worst difference between two velocity fields, cell for cell.
fn worst(a: &Volume, b: &Volume) -> f32 {
    a.velocity
        .iter()
        .zip(&b.velocity)
        .flat_map(|(x, y)| (0..3).map(move |i| (x[i] - y[i]).abs()))
        .fold(0.0f32, f32::max)
}

#[test]
fn gradient_and_subtract_over_a_forced_multi_slab_field_match_a_whole_field() {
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
    // The divergence pass fills the grid velocity the subtract reads.
    whole.curl_divergence_once(&params()).expect("divergence");
    split.curl_divergence_once(&params()).expect("divergence");

    // A pressure that turns along z, so a wrong halo shows at every seam.
    let cells = (size * size * size) as usize;
    let mut pressure = vec![0.0f32; cells];
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let index = (x + size * (y + size * z)) as usize;
                let yf = y as f32 / size as f32;
                let zf = z as f32 / size as f32;
                pressure[index] = (zf * 15.0).sin() * 0.2 + 0.3 * zf + 0.1 * yf;
            }
        }
    }
    let zeros = vec![0.0f32; cells];
    whole.load_pressure(&zeros, &pressure).expect("pressure");
    split.load_pressure(&zeros, &pressure).expect("pressure");
    whole.gradient_once(&params()).expect("gradient");
    split.gradient_once(&params()).expect("gradient");

    let a = whole.read_volume().expect("read");
    let b = split.read_volume().expect("read");
    let difference = worst(&a, &b);
    println!("gradient worst cell difference {difference}");
    println!(
        "whole first {:?} split first {:?}",
        a.velocity[0], b.velocity[0]
    );

    assert!(difference < 1.0e-5, "the velocity differs by {difference}");
}
