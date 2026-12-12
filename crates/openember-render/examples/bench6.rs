//! Times 128-cubed steps at six fixed substeps on the available device.

use std::time::Instant;

use openember_core::{Grid, SimParams, Solver, Volume};
use openember_gpu::{GpuSolver, headless};

fn main() {
    let gpu = headless().expect("a Vulkan adapter");
    let grid = Grid {
        size: [128; 3],
        cell_size: 2.16 / 128.0,
    };
    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("solver");
    let cells = grid.cell_count();
    let mut volume = Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    };
    let params = SimParams {
        substeps: 6,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 0.5,
        turbulence: 0.5,
        ..SimParams::default()
    };
    solver.step(&mut volume, &params).expect("warmup");
    let start = Instant::now();
    for _ in 0..3 {
        solver.step_device(&params).expect("step");
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0 / 3.0;
    println!(
        "{}: 128^3, 6 substeps, {ms:.1} ms/step",
        gpu.adapter_info.name
    );
}
