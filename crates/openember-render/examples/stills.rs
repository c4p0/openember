//! Renders two 720p stills: a cool smoke plume and a hot fire plume.

use std::path::Path;
use std::time::Instant;

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_render::{RenderSettings, render_screenshot, source_noise};

const SIZE: u32 = 48;
const CELL_SIZE: f32 = 0.045;
fn main() {
    let samples: u32 = std::env::args()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(64);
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
        size: [SIZE, SIZE, SIZE],
        cell_size: CELL_SIZE,
    };
    let settings = [
        (
            "plume_smoke",
            0.9,
            100,
            50,
            SimParams {
                cooling: 0.6,
                buoyancy: 2.0,
                vorticity: 0.8,
                turbulence: 1.2,
                pressure_iterations: 12,
                gravity: [0.0, 0.0, 0.0],
                ..SimParams::default()
            },
            RenderSettings {
                exposure: 1.9,
                white_point: 6.0,
                bloom: 0.12,
                bloom_threshold: 1.0,
                smoke_sigma: 7.0,
                emission: 0.0,
                fire_threshold: 1.6,
                zoom: 1.0,
                detail: 1.0,
                solid: 0,
            },
        ),
        (
            "plume_fire",
            6.0,
            100,
            90,
            SimParams {
                cooling: 0.45,
                buoyancy: 1.5,
                vorticity: 3.2,
                turbulence: 5.0,
                pressure_iterations: 12,
                gravity: [0.0, 0.0, 0.0],
                ..SimParams::default()
            },
            RenderSettings {
                exposure: 2.2,
                white_point: 6.0,
                bloom: 0.50,
                bloom_threshold: 1.1,
                smoke_sigma: 4.5,
                emission: 1.0,
                fire_threshold: 0.9,
                zoom: 1.0,
                detail: 1.0,
                solid: 0,
            },
        ),
    ];

    for (name, heat, steps, inject_steps, params, render) in settings {
        let mut solver = CpuSolver::new(grid).expect("solver");
        let mut volume = empty_volume(grid);
        for step in 0..steps {
            if step < inject_steps {
                inject(&mut volume, grid, heat, step);
            }
            solver.step(&mut volume, &params).expect("step");
        }
        let mut peak_density = 0.0f32;
        let mut peak_temperature = 0.0f32;
        let mut mass = 0.0f32;
        let mut mass_y = 0.0f32;
        for (i, &density) in volume.density.iter().enumerate() {
            peak_density = peak_density.max(density);
            peak_temperature = peak_temperature.max(volume.temperature[i]);
            mass += density;
            let y = (i / SIZE as usize) % SIZE as usize;
            mass_y += density * y as f32;
        }
        println!(
            "{name}: peak density {peak_density:.2}, peak temperature {peak_temperature:.2}, plume centroid y {:.1}",
            if mass > 0.0 { mass_y / mass } else { 0.0 }
        );
        let path = format!("assets/screenshots/{name}.png");
        let start = Instant::now();
        render_screenshot(
            &gpu.device,
            &gpu.queue,
            grid,
            &volume,
            1280,
            720,
            &render,
            samples,
            Path::new(&path),
        )
        .expect("screenshot");
        let elapsed = start.elapsed();
        println!(
            "{name}: 1280x720, {samples} samples in {:.1} ms ({:.2} ms/sample) -> {}",
            elapsed.as_secs_f64() * 1.0e3,
            elapsed.as_secs_f64() * 1.0e3 / f64::from(samples),
            path
        );
    }
}

fn curl_magnitude(volume: &Volume, grid: Grid, x: u32, y: u32, z: u32) -> f32 {
    let [nx, ny, nz] = grid.size;
    let at = |x: u32, y: u32, z: u32| volume.velocity[(x + nx * (y + ny * z)) as usize];
    let x0 = x.saturating_sub(1);
    let x1 = (x + 1).min(nx - 1);
    let y0 = y.saturating_sub(1);
    let y1 = (y + 1).min(ny - 1);
    let z0 = z.saturating_sub(1);
    let z1 = (z + 1).min(nz - 1);
    let dx = 1.0 / (x1 - x0).max(1) as f32;
    let dy = 1.0 / (y1 - y0).max(1) as f32;
    let dz = 1.0 / (z1 - z0).max(1) as f32;
    let curl = [
        (at(x, y1, z)[2] - at(x, y0, z)[2]) * dy - (at(x, y, z1)[1] - at(x, y, z0)[1]) * dz,
        (at(x1, y, z)[0] - at(x0, y, z)[0]) * dx - (at(x, y, z1)[2] - at(x, y, z0)[2]) * dz,
        (at(x, y, z1)[0] - at(x, y, z0)[0]) * dz - (at(x1, y, z)[1] - at(x0, y, z)[1]) * dx,
    ];
    (curl[0] * curl[0] + curl[1] * curl[1] + curl[2] * curl[2]).sqrt()
}

fn empty_volume(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

fn inject(volume: &mut Volume, grid: Grid, heat: f32, step: usize) {
    let [nx, ny, nz] = grid.size;
    let center_x = nx as f32 * 0.5;
    let center_z = nz as f32 * 0.5;
    let radius_squared = 14.0;
    let pulse = 0.75 + 0.25 * (step as f32 * 0.11).sin();
    let noise = if heat > 1.0 { 0.9 } else { 0.55 };
    for z in 0..nz {
        for x in 0..nx {
            let dx = x as f32 - center_x;
            let dz = z as f32 - center_z;
            let distance = dx * dx + dz * dz;
            if distance >= radius_squared {
                continue;
            }
            let mut falloff = 1.0 - distance / radius_squared;
            if heat > 1.0 {
                falloff *= 0.75 + 0.25 * (3.0 * dz.atan2(dx)).sin().abs();
            }
            for y in 0..3 {
                let i = (x + nx * (y + ny * z)) as usize;
                let n = source_noise(
                    [
                        x as f32 * 0.45,
                        y as f32 * 0.5 + step as f32 * 0.06,
                        z as f32 * 0.45,
                    ],
                    0x51ED,
                ) * 2.0
                    - 1.0;
                if heat > 1.0 && n < -0.05 {
                    continue;
                }
                let curl = curl_magnitude(volume, grid, x, y, z);
                let jitter = (1.0 + noise * n * 1.6).clamp(0.05, 2.6);
                let breakup = (1.0 + curl * 0.8).clamp(0.2, 2.8);
                volume.density[i] = (volume.density[i] + 0.7 * falloff * pulse * jitter).min(2.8);
                volume.temperature[i] = volume.temperature[i]
                    .max(heat * (0.25 + 0.75 * falloff) * jitter.max(0.3) * breakup);
                volume.velocity[i][0] += dx * 0.01 * falloff;
                volume.velocity[i][1] += 0.3 * falloff * (0.6 + 0.8 * jitter);
                volume.velocity[i][2] += dz * 0.01 * falloff;
            }
        }
    }
}
