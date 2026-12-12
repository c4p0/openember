//! Times one 128^3 step with and without the host copy, and the readback alone.

use std::time::Instant;

use openember_core::{Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

fn main() {
    let gpu = headless().expect("GPU");
    let grid = Grid {
        size: [128; 3],
        cell_size: 2.16 / 128.0,
    };
    let params = SimParams {
        substeps: 4,
        adaptive_substeps: false,
        turbulence: 0.5,
        ..SimParams::default()
    };
    let mut volume = Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    };
    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).unwrap();
    solver.step(&mut volume, &params).unwrap();

    let mut copied = [0.0f64; 5];
    let mut device = [0.0f64; 5];
    let mut reads = [0.0f64; 5];
    for i in 0..5 {
        let start = Instant::now();
        solver.step(&mut volume, &params).unwrap();
        copied[i] = start.elapsed().as_secs_f64() * 1e3;
        let start = Instant::now();
        solver.step_device(&params).unwrap();
        device[i] = start.elapsed().as_secs_f64() * 1e3;
        let start = Instant::now();
        solver.read_volume().unwrap();
        reads[i] = start.elapsed().as_secs_f64() * 1e3;
    }
    fn median(values: &mut [f64; 5]) -> f64 {
        values.sort_by(|a, b| a.total_cmp(b));
        values[2]
    }
    println!(
        "128^3, 4 substeps: step with copy {:.1} ms, device step {:.1} ms, readback alone {:.1} ms, removed {:.1} ms",
        median(&mut copied),
        median(&mut device),
        median(&mut reads),
        median(&mut copied) - median(&mut device)
    );
}
