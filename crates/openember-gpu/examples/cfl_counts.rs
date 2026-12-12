//! Runs 120 plume frames on the device path and prints the CFL substep counts.

use openember_core::{Grid, SimParams, Solver};
use openember_gpu::{GpuSolver, headless};

fn main() {
    let gpu = headless().expect("GPU");
    let grid = Grid {
        size: [128; 3],
        cell_size: 2.16 / 128.0,
    };
    let params = SimParams {
        substeps: 8,
        adaptive_substeps: true,
        buoyancy: 2.0,
        vorticity: 0.8,
        cooling: 0.6,
        turbulence: 1.2,
        pressure_iterations: 16,
        gravity: [0.0, 0.0, 0.0],
        ..SimParams::default()
    };
    let mut solver = GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).unwrap();
    let mut counts = [0u32; 9];
    let mut min = u32::MAX;
    let mut max = 0;
    for _ in 0..120 {
        solver.inject_plume(&params, 0.55);
        solver.step_device(&params).unwrap();
        let count = solver.last_substeps();
        counts[count as usize] += 1;
        min = min.min(count);
        max = max.max(count);
    }
    println!("120 frames, 128^3: chosen substeps {min}..{max}");
    print!("histogram:");
    for (count, frames) in counts.iter().enumerate() {
        if *frames > 0 {
            print!(" {count}x{frames}");
        }
    }
    println!();
}
