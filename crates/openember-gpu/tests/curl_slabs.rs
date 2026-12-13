//! Curl and divergence over a field cut into slabs give the same values as one
//! buffer.
//!
//! Both passes read the velocity at their six neighbours, so each slab takes
//! the two halo planes from the slabs beside it. These tests compare that path
//! with the whole-grid path inside the same build.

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
                    // A turning field, so curl and divergence are not zero.
                    let turn = x as f32 * 0.01;
                    volume.velocity[index] = [0.05 + turn, -0.03 * turn, 0.06 - turn];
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

/// The worst difference between two fields, cell for cell.
fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max)
}

#[test]
fn curl_and_divergence_over_a_forced_multi_slab_field_match_a_whole_field() {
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
    whole.curl_divergence_once(&params()).expect("curl");
    split.curl_divergence_once(&params()).expect("curl");

    let divergence_whole = whole.divergence_values().expect("read");
    let divergence_split = split.divergence_values().expect("read");
    let curl_whole = whole.curl_magnitude_values().expect("read");
    let curl_split = split.curl_magnitude_values().expect("read");

    let divergence_worst = worst(&divergence_whole, &divergence_split);
    let curl_worst = worst(&curl_whole, &curl_split);
    println!("divergence worst cell difference {divergence_worst}");
    println!("curl magnitude worst cell difference {curl_worst}");

    assert!(
        divergence_worst < 1.0e-5,
        "divergence differs by {divergence_worst}"
    );
    assert!(
        curl_worst < 1.0e-5,
        "curl magnitude differs by {curl_worst}"
    );
}
