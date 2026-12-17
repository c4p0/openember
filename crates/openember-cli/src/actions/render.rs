//! `render still`.

use std::path::PathBuf;
use std::time::Instant;

use openember_io::{density_front, write_rgba_png};
use openember_render::{RenderSettings, render_screenshot};
use serde_json::json;

use crate::CliError;
use crate::parse::{Parsed, parse_size};
use crate::sim;

use super::{Output, backend_text, backend_value, export_error, read_scene};

/// Renders one frame of a scene to a PNG.
pub fn render_still(parsed: &Parsed) -> Result<Output, CliError> {
    let (scene, scene_path) = read_scene(parsed.arg(0))?;
    let frame = parsed.number("--frame");
    let out = PathBuf::from(parsed.flag("--out").unwrap_or("still.png"));
    let (width, height) = parse_size(parsed.flag("--size").unwrap_or("1280x720"))
        .ok_or_else(|| CliError::usage("--size must be WIDTHxHEIGHT"))?;
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let grid = sim::grid(res);
    let mut engine = sim::engine(&mut backend, grid)?;
    let mut last = None;
    sim::simulate(&scene, grid, &mut engine, 20, frame, |_, volume| {
        last = Some(volume.clone());
        Ok(())
    })?;
    let volume = last.unwrap_or_else(|| sim::empty(grid));
    let start = Instant::now();

    let settings = RenderSettings {
        exposure: scene.render.exposure,
        white_point: 6.0,
        bloom: 0.12,
        bloom_threshold: 1.0,
        smoke_sigma: scene.render.smoke_sigma,
        emission: scene.render.emission,
        fire_threshold: scene.render.fire_threshold,
        zoom: scene.render.zoom,
        detail: 1.0,
        solid: 0,
    };
    let mut renderer = "gpu";
    let mut render_note = None;
    // `OPENEMBER_CPU=1` forces the whole command onto the CPU path, including
    // the still renderer, so headless CI never compiles the volume shader on a
    // software adapter (WARP on the Windows runner crashed inside the driver).
    let forced_cpu = std::env::var("OPENEMBER_CPU").is_ok_and(|value| value == "1");
    let gpu_ready = if forced_cpu {
        render_note = Some("OPENEMBER_CPU=1: front-view CPU image used".to_string());
        false
    } else {
        match openember_gpu::headless() {
            Ok(gpu) => {
                let rendered = render_screenshot(
                    &gpu.device,
                    &gpu.queue,
                    grid,
                    &volume,
                    width,
                    height,
                    &settings,
                    64,
                    &out,
                );
                match rendered {
                    Ok(()) => true,
                    Err(error) => {
                        render_note = Some(format!(
                            "GPU render failed ({error}); front-view CPU image used"
                        ));
                        false
                    }
                }
            }
            Err(error) => {
                render_note = Some(format!(
                    "no GPU renderer ({error}); front-view CPU image used"
                ));
                false
            }
        }
    };
    if !gpu_ready {
        renderer = "cpu-projection";
        let rgba = density_front(&grid, &volume, width, height).map_err(export_error)?;
        let composed = compose_dark(&rgba);
        write_rgba_png(&out, width, height, &composed).map_err(export_error)?;
    }
    let elapsed = start.elapsed().as_secs_f64() * 1.0e3;
    let bytes = std::fs::metadata(&out).map(|meta| meta.len()).unwrap_or(0);
    let text = format!(
        "rendered {} at {width}x{height} with {renderer} in {elapsed:.0} ms; {bytes} bytes; scene {} at {}",
        out.display(),
        scene_path.display(),
        backend_text(&backend, res)
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("scene".to_owned(), json!(scene_path));
    fields.insert("out".to_owned(), json!(out));
    fields.insert("frame".to_owned(), json!(frame));
    fields.insert("width".to_owned(), json!(width));
    fields.insert("height".to_owned(), json!(height));
    fields.insert("renderer".to_owned(), json!(renderer));
    fields.insert("samples".to_owned(), json!(64));
    fields.insert("render_note".to_owned(), json!(render_note));
    fields.insert("bytes".to_owned(), json!(bytes));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    Ok(Output { text, value })
}

/// Puts a front-view RGBA image over the same dark background as the sheet.
fn compose_dark(rgba: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; rgba.len()];
    for (source, target) in rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<4>().0)
    {
        let alpha = u32::from(source[3]);
        for channel in 0..3 {
            let over = u32::from(source[channel]) * alpha;
            let under = [18u32, 18, 22][channel] * (255 - alpha);
            target[channel] = ((over + under) / 255) as u8;
        }
        target[3] = 255;
    }
    out
}
