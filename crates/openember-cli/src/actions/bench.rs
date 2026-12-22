//! `benchmark`, and its resolution matrix.

use std::time::Instant;

use openember_core::{SimParams, Solver};
use openember_gpu::GpuSolver;
use openember_render::{LookSettings, RenderSettings, VolumeRenderer};
use serde_json::json;

use crate::CliError;
use crate::parse::{Parsed, parse_size};
use crate::sim;

use super::{Output, backend_text, backend_value};

/// Times a fixed workload on the chosen backend.
pub fn benchmark(parsed: &Parsed) -> Result<Output, CliError> {
    if parsed.switch("--matrix") {
        if parsed.flag("--frame").is_some() {
            return Err(CliError::usage("--matrix times solver steps, not --frame"));
        }
        return benchmark_matrix();
    }
    if let Some(size) = parsed.flag("--frame") {
        let size =
            parse_size(size).ok_or_else(|| CliError::usage("--frame must be WIDTHxHEIGHT"))?;
        return benchmark_frame(parsed, size);
    }
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let grid = sim::grid(res);
    let mut engine = sim::engine(&mut backend, grid)?;
    let steps = parsed.number("--steps").max(1);
    let params = workload(parsed);
    let mut volume = sim::empty(grid);
    sim::seed_explosion(&mut volume, grid);
    engine.step(&mut volume, &params)?;
    let device_only = parsed.switch("--device");
    let start = Instant::now();
    for _ in 0..steps {
        if device_only {
            engine.step_device(&params)?;
        } else {
            engine.step(&mut volume, &params)?;
        }
    }
    let elapsed = start.elapsed().as_secs_f64() * 1.0e3;
    let per_step = elapsed / f64::from(steps);
    let rate = 1000.0 / per_step;
    let adapter_line = match &backend.adapter {
        Some(adapter) => format!(
            " | adapter {} | driver {} {} | {} {}",
            adapter.name, adapter.driver, adapter.driver_info, adapter.backend, adapter.device_type
        ),
        None => String::new(),
    };
    let text = format!(
        "{steps} steps at {} in {elapsed:.1} ms ({per_step:.2} ms/step, {rate:.1} steps/s){adapter_line}",
        backend_text(&backend, res)
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("steps".to_owned(), json!(steps));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    fields.insert("ms_per_step".to_owned(), json!(per_step));
    fields.insert("steps_per_second".to_owned(), json!(rate));
    fields.insert("substeps".to_owned(), json!(params.substeps));
    fields.insert(
        "adaptive_substeps".to_owned(),
        json!(params.adaptive_substeps),
    );
    fields.insert("device_only".to_owned(), json!(device_only));
    fields.insert("host".to_owned(), json!(host_name()));
    fields.insert(
        "hardware_gpu".to_owned(),
        json!(
            backend
                .adapter
                .as_ref()
                .is_some_and(|adapter| adapter.device_type != "Cpu")
        ),
    );
    Ok(Output { text, value })
}

/// The timed solver settings, with the `--substeps` choice.
fn workload(parsed: &Parsed) -> SimParams {
    let mut params = SimParams {
        buoyancy: 2.0,
        vorticity: 0.8,
        turbulence: 1.2,
        ..SimParams::default()
    };
    // A fixed substep count gives a repeatable timing without the adaptive CFL
    // reduction choosing a different count for each run.
    if let Some(substeps) = parsed
        .flag("--substeps")
        .and_then(|text| text.parse::<u32>().ok())
    {
        params.substeps = substeps.max(1);
        params.adaptive_substeps = false;
    }
    params
}

/// Times whole frames on the device: one solver step, then one sample of the
/// fire look at `size` straight from the solver textures, as the viewport does
/// while it plays. The window, its interface and the wait for the screen are
/// not in the number.
fn benchmark_frame(parsed: &Parsed, size: (u32, u32)) -> Result<Output, CliError> {
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let fail = |error: String| CliError::new("render", error);
    let gpu = backend.take_gpu().ok_or_else(|| {
        CliError::new(
            "sim",
            "a whole frame is drawn on the GPU, and no GPU is in use",
        )
    })?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let grid = sim::grid(res);
    let mut solver = GpuSolver::new(device.clone(), queue.clone(), grid)
        .map_err(|error| fail(error.to_string()))?;
    let params = workload(parsed);
    let mut volume = sim::empty(grid);
    sim::seed_explosion(&mut volume, grid);
    solver
        .step(&mut volume, &params)
        .map_err(|error| fail(error.to_string()))?;

    let mut renderer = VolumeRenderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb)
        .map_err(|error| fail(error.to_string()))?;
    renderer.set_look(LookSettings::fire());
    renderer
        .set_volume_gpu(
            device,
            grid,
            solver.density_texture(),
            solver.temperature_texture(),
        )
        .map_err(|error| fail(error.to_string()))?;
    renderer.set_age_gpu(device, solver.age_texture());
    renderer.set_fuel_gpu(device, solver.fuel_texture());
    let view = device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("benchmark frame"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default());
    let settings = RenderSettings {
        emission: 1.0,
        ..RenderSettings::default()
    };

    let frames = parsed.number("--steps").max(1);
    let mut solver_ms = Vec::with_capacity(frames as usize);
    let mut frame_ms = Vec::with_capacity(frames as usize);
    // The first frame builds the render targets, so it is not timed.
    for frame in 0..=frames {
        let start = Instant::now();
        solver
            .step_device(&params)
            .map_err(|error| fail(error.to_string()))?;
        let stepped = start.elapsed().as_secs_f64() * 1.0e3;
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        renderer.render(
            device,
            queue,
            &mut encoder,
            &view,
            None,
            [size.0, size.1],
            size.0 as f32 / size.1 as f32,
            frame,
            &settings,
            true,
            false,
        );
        let index = queue.submit(Some(encoder.finish()));
        device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(index),
                timeout: None,
            })
            .map_err(|error| fail(error.to_string()))?;
        if frame > 0 {
            solver_ms.push(stepped);
            frame_ms.push(start.elapsed().as_secs_f64() * 1.0e3);
        }
    }
    let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
    let (solver_mean, frame_mean) = (mean(&solver_ms), mean(&frame_ms));
    let slowest = frame_ms.iter().copied().fold(0.0, f64::max);
    let text = format!(
        "{frames} frames of {}x{} at {}, {} substeps: {frame_mean:.2} ms/frame ({:.1} frames/s, slowest {slowest:.2} ms), solver {solver_mean:.2} ms, render {:.2} ms",
        size.0,
        size.1,
        backend_text(&backend, res),
        solver.last_substeps(),
        1000.0 / frame_mean,
        frame_mean - solver_mean,
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    for (key, entry) in [
        ("frames", json!(frames)),
        ("frame_size", json!([size.0, size.1])),
        ("ms_per_frame", json!(frame_mean)),
        ("slowest_ms", json!(slowest)),
        ("solver_ms", json!(solver_mean)),
        ("render_ms", json!(frame_mean - solver_mean)),
        ("substeps", json!(solver.last_substeps())),
        ("adaptive_substeps", json!(params.adaptive_substeps)),
        ("host", json!(host_name())),
        (
            "hardware_gpu",
            json!(gpu.adapter_info.device_type != wgpu::DeviceType::Cpu),
        ),
    ] {
        fields.insert(key.to_owned(), entry);
    }
    Ok(Output { text, value })
}

/// 32/64/128 cubed at 1, 4 and 8 substeps, on the chosen backend.
fn benchmark_matrix() -> Result<Output, CliError> {
    let mut rows = Vec::new();
    let mut text = String::from("res  ceiling  used  backend  ms/step\n");
    for res in [32, 64, 128] {
        for substeps in [1, 4, 8] {
            let forced = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
            let (mut backend, res) = if forced {
                sim::cpu_backend(res)
            } else {
                sim::select(res, false)?
            };
            let grid = sim::grid(res);
            let mut engine = sim::engine(&mut backend, grid)?;
            let gpu = backend.name == "gpu";
            let mut volume = sim::empty(grid);
            sim::seed_explosion(&mut volume, grid);
            let params = SimParams {
                substeps,
                adaptive_substeps: false,
                buoyancy: 2.0,
                vorticity: 0.5,
                turbulence: 0.5,
                ..SimParams::default()
            };
            engine.step(&mut volume, &params)?;
            let timed = if res >= 128 { 1 } else { 2 };
            let start = Instant::now();
            for _ in 0..timed {
                if gpu {
                    engine.step_device(&params)?;
                } else {
                    engine.step(&mut volume, &params)?;
                }
            }
            let per_step = start.elapsed().as_secs_f64() * 1.0e3 / f64::from(timed);
            let used = engine.last_substeps();
            text.push_str(&format!(
                "{res:>3}  {substeps:>7}  {used:>4}  {:<7}  {per_step:.1}\n",
                backend.name
            ));
            rows.push(json!({
                "res": res,
                "substeps": substeps,
                "used_substeps": used,
                "steps": timed,
                "ms_per_step": per_step,
                "backend": backend.name,
                "device": backend.device,
                "fallback": backend.fallback,
            }));
        }
    }
    Ok(Output {
        text,
        value: json!({ "rows": rows }),
    })
}

/// The machine name, from the environment or the kernel, without a new crate.
fn host_name() -> String {
    for key in ["HOSTNAME", "COMPUTERNAME"] {
        if let Ok(value) = std::env::var(key)
            && !value.trim().is_empty()
        {
            return value.trim().to_owned();
        }
    }
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|value| value.trim().to_owned())
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}
