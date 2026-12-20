//! `benchmark`, and its resolution matrix.

use std::time::Instant;

use openember_core::SimParams;
use serde_json::json;

use crate::CliError;
use crate::parse::Parsed;
use crate::sim;

use super::{Output, backend_text, backend_value};

/// Times a fixed workload on the chosen backend.
pub fn benchmark(parsed: &Parsed) -> Result<Output, CliError> {
    if parsed.switch("--matrix") {
        return benchmark_matrix();
    }
    let (mut backend, res) = sim::select(parsed.number("--res"), parsed.switch("--allow-large"))?;
    let grid = sim::grid(res);
    let mut engine = sim::engine(&mut backend, grid)?;
    let steps = parsed.number("--steps").max(1);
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
    let text = format!(
        "{steps} steps at {} in {elapsed:.1} ms ({per_step:.2} ms/step, {rate:.1} steps/s)",
        backend_text(&backend, res)
    );
    let mut value = backend_value(&backend, res);
    let fields = value.as_object_mut().expect("object");
    fields.insert("steps".to_owned(), json!(steps));
    fields.insert("elapsed_ms".to_owned(), json!(elapsed));
    fields.insert("ms_per_step".to_owned(), json!(per_step));
    fields.insert("steps_per_second".to_owned(), json!(rate));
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
