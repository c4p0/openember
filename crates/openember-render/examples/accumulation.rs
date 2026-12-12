//! Renders one 720p still at 1, 16 and 64 accumulated samples and reports the
//! high-pass standard deviation in a flat patch.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::Instant;

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_render::{RenderSettings, render_screenshot, source_noise};

const SIZE: u32 = 48;
const CELL_SIZE: f32 = 0.045;
const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

fn main() {
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    println!(
        "device: {} | {:?} | {:?}",
        gpu.adapter_info.name, gpu.adapter_info.backend, gpu.adapter_info.device_type
    );

    let grid = Grid {
        size: [SIZE; 3],
        cell_size: CELL_SIZE,
    };
    let params = SimParams {
        cooling: 0.6,
        buoyancy: 2.0,
        vorticity: 1.1,
        turbulence: 1.8,
        pressure_iterations: 12,
        gravity: [0.0, 0.0, 0.0],
        ..SimParams::default()
    };
    let mut solver = CpuSolver::new(grid).expect("solver");
    let mut volume = empty(grid);
    for step in 0..150 {
        if step < 75 {
            inject(&mut volume, grid, 0.9, step);
        }
        solver.step(&mut volume, &params).expect("step");
    }
    let settings = RenderSettings {
        exposure: 2.0,
        white_point: 6.0,
        bloom: 0.10,
        bloom_threshold: 1.0,
        smoke_sigma: 7.0,
        emission: 0.0,
        fire_threshold: 1.6,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    };

    for samples in [1, 16, 64] {
        let path = format!("assets/screenshots/accum_{samples}.png");
        let start = Instant::now();
        render_screenshot(
            &gpu.device,
            &gpu.queue,
            grid,
            &volume,
            WIDTH,
            HEIGHT,
            &settings,
            samples,
            Path::new(&path),
        )
        .expect("screenshot");
        let elapsed = start.elapsed().as_secs_f64() * 1.0e3;
        let (plain, high_pass) = noise(&path);
        println!(
            "{samples:>2} samples: {elapsed:8.1} ms ({:.1} ms/sample), patch std {plain:.4}, high-pass std {high_pass:.4} -> {path}",
            elapsed / f64::from(samples)
        );
    }
}

/// Plain luminance std and the std after removing a 3x3 local mean, over a
/// patch of ground near the contact shadow.
fn noise(path: &str) -> (f32, f32) {
    let file = File::open(path).expect("PNG");
    let decoder = png::Decoder::new(BufReader::new(file));
    let mut reader = decoder.read_info().expect("PNG header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("size")];
    let info = reader.next_frame(&mut buffer).expect("PNG pixels");
    let width = info.width as usize;
    let data = &buffer[..info.buffer_size()];
    let patch = (560..720, 520..640);
    let luminance = |x: usize, y: usize| {
        let index = (x + y * width) * 3;
        0.2126 * data[index] as f32
            + 0.7152 * data[index + 1] as f32
            + 0.0722 * data[index + 2] as f32
    };
    let mut values = Vec::new();
    let mut residuals = Vec::new();
    for y in patch.1.clone() {
        for x in patch.0.clone() {
            values.push(luminance(x, y));
            let mut local = 0.0;
            for dy in -1..=1i32 {
                for dx in -1..=1i32 {
                    local += luminance((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                }
            }
            residuals.push(luminance(x, y) - local / 9.0);
        }
    }
    fn std(values: &[f32]) -> f32 {
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        (values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f32>()
            / values.len() as f32)
            .sqrt()
    }
    (std(&values), std(&residuals))
}

fn empty(grid: Grid) -> Volume {
    Volume {
        density: vec![0.0; grid.cell_count()],
        temperature: vec![0.0; grid.cell_count()],
        velocity: vec![[0.0; 3]; grid.cell_count()],
    }
}

fn inject(volume: &mut Volume, grid: Grid, heat: f32, step: usize) {
    let [nx, ny, nz] = grid.size;
    let center_x = nx as f32 * 0.5;
    let center_z = nz as f32 * 0.5;
    let radius_squared = 14.0;
    let pulse = 0.75 + 0.25 * (step as f32 * 0.11).sin();
    for z in 0..nz {
        for x in 0..nx {
            let dx = x as f32 - center_x;
            let dz = z as f32 - center_z;
            let distance = dx * dx + dz * dz;
            if distance >= radius_squared {
                continue;
            }
            let falloff = 1.0 - distance / radius_squared;
            for y in 0..3 {
                let i = (x + nx * (y + ny * z)) as usize;
                let n = source_noise(
                    [x as f32 * 0.35, y as f32 * 0.6, z as f32 * 0.35],
                    0x51ED + step as u32 * 17,
                ) * 2.0
                    - 1.0;
                let jitter = (1.0 + 0.55 * n * 1.4).clamp(0.05, 2.4);
                volume.density[i] = (volume.density[i] + 0.7 * falloff * pulse * jitter).min(2.8);
                volume.temperature[i] =
                    volume.temperature[i].max(heat * (0.25 + 0.75 * falloff) * jitter.max(0.3));
                volume.velocity[i][0] += dx * 0.01 * falloff;
                volume.velocity[i][1] += 0.3 * falloff * (0.6 + 0.8 * jitter);
                volume.velocity[i][2] += dz * 0.01 * falloff;
            }
        }
    }
}
