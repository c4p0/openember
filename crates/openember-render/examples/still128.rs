//! One 128^3 plume still, solved on the GPU and rendered through the same
//! `set_volume_gpu` and `render` calls as the app's live view.

use std::path::Path;
use std::time::Instant;

use openember_core::{Grid, SimParams};
use openember_gpu::{GpuSolver, headless};
use openember_render::{RenderSettings, render_screenshot_gpu};

const SIZE: u32 = 128;
const CELL_SIZE: f32 = 2.16 / SIZE as f32;
const STEPS: usize = 110;

fn main() {
    let gpu = match headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    let grid = Grid {
        size: [SIZE; 3],
        cell_size: CELL_SIZE,
    };
    let params = SimParams {
        substeps: 1,
        adaptive_substeps: false,
        buoyancy: 2.0,
        vorticity: 1.0,
        cooling: 0.6,
        turbulence: 1.5,
        pressure_iterations: 8,
        gravity: [0.0, 0.0, 0.0],
        ..SimParams::default()
    };
    let mut solver =
        GpuSolver::new(gpu.device.clone(), gpu.queue.clone(), grid).expect("GPU solver");

    let start = Instant::now();
    for _ in 0..STEPS {
        solver.inject_plume(&params, 0.55);
        solver.step_device(&params).expect("device step");
    }
    println!(
        "solved {SIZE}^3, {STEPS} device steps in {:.1} s",
        start.elapsed().as_secs_f64()
    );

    let settings = RenderSettings {
        exposure: 2.4,
        white_point: 6.0,
        bloom: 0.12,
        bloom_threshold: 1.0,
        smoke_sigma: 6.0,
        emission: 0.0,
        fire_threshold: 1.6,
        zoom: 2.4,
        detail: 1.0,
        solid: 0,
    };
    let path = "assets/screenshots/plume_128.png";
    let start = Instant::now();
    render_screenshot_gpu(
        &gpu.device,
        &gpu.queue,
        grid,
        solver.density_texture(),
        solver.temperature_texture(),
        1280,
        720,
        &settings,
        64,
        Path::new(path),
    )
    .expect("screenshot");
    println!(
        "1280x720, 64 samples in {:.1} s -> {path}",
        start.elapsed().as_secs_f64()
    );
}
