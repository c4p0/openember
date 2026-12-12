//! Frame time of the viewport path: legacy look, new look high, new look low.

use std::time::Instant;

use openember_core::{CpuSolver, Grid, SimParams, Solver, Volume};
use openember_render::{LookSettings, RenderSettings, VolumeRenderer};

const SIZE: u32 = 64;
const FRAMES: u32 = 24;

fn main() {
    let gpu = match openember_gpu::headless() {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("SKIP: no GPU adapter: {error}");
            return;
        }
    };
    println!("device: {}", gpu.adapter_info.name);
    let grid = Grid {
        size: [SIZE; 3],
        cell_size: 0.034,
    };
    let mut solver = CpuSolver::new(grid).expect("solver");
    let mut volume = empty(grid);
    let params = SimParams {
        cooling: 0.5,
        buoyancy: 1.6,
        vorticity: 2.4,
        turbulence: 3.0,
        pressure_iterations: 10,
        gravity: [0.0, 0.0, 0.0],
        ..SimParams::default()
    };
    for step in 0..70 {
        if step < 45 {
            inject(&mut volume, grid, step);
        }
        solver.step(&mut volume, &params).expect("step");
    }

    let settings = RenderSettings {
        exposure: 1.2,
        white_point: 8.0,
        bloom: 0.12,
        bloom_threshold: 1.0,
        smoke_sigma: 5.0,
        emission: 0.6,
        fire_threshold: 1.2,
        zoom: 1.0,
        detail: 1.0,
        solid: 0,
    };
    let mut legacy = LookSettings::legacy();
    legacy.bloom = 0.12;
    let mut high = LookSettings::fire();
    high.quality = 1;
    high.exposure = 1.2;
    high.bloom = 0.12;
    high.dof_strength = 0.4;
    high.dof_focus = 1.2;
    high.lights[0] = openember_render::LookLight {
        position: [0.0, 0.0, 0.0],
        radius: 0.9,
        color: [1.0, 0.6, 0.3],
        strength: 2.0,
    };
    let mut low = high;
    low.quality = 0;

    for (name, look) in [("legacy", legacy), ("look high", high), ("look low", low)] {
        let mut renderer =
            VolumeRenderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8UnormSrgb)
                .expect("renderer");
        renderer.set_look(look);
        renderer
            .set_volume(&gpu.device, &gpu.queue, grid, &volume)
            .expect("volume");
        let (width, height) = (1280u32, 720u32);
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("bench target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut total = 0.0f64;
        for frame in 0..FRAMES {
            let mut encoder = gpu
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            let start = Instant::now();
            renderer.render(
                &gpu.device,
                &gpu.queue,
                &mut encoder,
                &view,
                None,
                [width, height],
                width as f32 / height as f32,
                frame,
                &settings,
                frame == 0,
                false,
            );
            gpu.queue.submit(Some(encoder.finish()));
            gpu.device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: None,
                })
                .expect("poll");
            if frame > 0 {
                total += start.elapsed().as_secs_f64() * 1.0e3;
            }
        }
        println!(
            "{name}: {:.1} ms a frame at 1280x720 ({} frames)",
            total / f64::from(FRAMES - 1),
            FRAMES - 1
        );
    }
}

fn empty(grid: Grid) -> Volume {
    let cells = grid.cell_count();
    Volume {
        density: vec![0.0; cells],
        temperature: vec![0.0; cells],
        velocity: vec![[0.0; 3]; cells],
    }
}

fn inject(volume: &mut Volume, grid: Grid, step: usize) {
    let [nx, ny, nz] = grid.size;
    let center = nx as f32 * 0.5;
    let pulse = 0.8 + 0.2 * (step as f32 * 0.2).sin();
    for z in 0..nz {
        for x in 0..nx {
            let dx = x as f32 - center;
            let dz = z as f32 - center;
            let distance = dx * dx + dz * dz;
            if distance >= 90.0 {
                continue;
            }
            let falloff = 1.0 - distance / 90.0;
            for y in 0..3 {
                let i = (x + nx * (y + ny * z)) as usize;
                volume.density[i] = (volume.density[i] + 0.8 * falloff * pulse).min(2.5);
                volume.temperature[i] = volume.temperature[i].max(2.4 * falloff);
                volume.velocity[i][1] += 0.4 * falloff;
            }
        }
    }
}
