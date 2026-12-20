//! What each table command does.
//!
//! One file per group of commands: `presets`, `sim_cmds`, `export`, `render`,
//! `bench` and `doctor`. They share the small helpers below.

mod bench;
mod blender;
mod doctor;
mod emitters;
mod export;
mod presets;
mod render;
mod render_farm;
mod sim_cmds;

use std::path::PathBuf;

use openember_io::{ExportError, Scene};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;
use crate::sim::Backend;

pub use presets::preset_scene;

/// One command result: a text line for humans and a JSON object for agents.
pub struct Output {
    /// Text mode output.
    pub text: String,
    /// JSON mode fields, merged under `version`, `command` and `ok`.
    pub value: Value,
}

/// Runs a parsed command.
pub fn dispatch(parsed: &Parsed) -> Result<Output, CliError> {
    match parsed.spec.name {
        "doctor" => doctor::doctor(),
        "new" => presets::new(parsed),
        "run" => sim_cmds::run(parsed),
        "step" => sim_cmds::step(parsed),
        "set" => sim_cmds::set(parsed),
        "export vdb" => export::export_vdb(parsed),
        "export flipbook" => export::export_flipbook(parsed),
        "render still" => render::render_still(parsed),
        "render" => render_farm::render_farm(parsed),
        "blender" => blender::blender(parsed),
        "emitters" => emitters::emitters(parsed),
        "params" => doctor::params(),
        "preset list" => presets::preset_list(),
        "preset apply" => presets::preset_apply(parsed),
        "benchmark" => bench::benchmark(parsed),
        other => Err(CliError::usage(format!("command {other} has no handler"))),
    }
}

/// Reads the scene named by the first argument.
fn read_scene(path: Option<&str>) -> Result<(Scene, PathBuf), CliError> {
    let path = path.ok_or_else(|| CliError::usage("a scene path is required"))?;
    let path = PathBuf::from(path);
    let scene = openember_io::load_scene(&path).map_err(export_error)?;
    Ok((scene, path))
}

/// Turns an export failure into a CLI error with a stable code.
fn export_error(error: ExportError) -> CliError {
    let code = match &error {
        ExportError::SceneVersion { .. } => "version",
        ExportError::UnknownPreset { .. } => "unknown_preset",
        ExportError::Read { .. } | ExportError::Write { .. } => "io",
        ExportError::Json { .. } => "scene",
        _ => "export",
    };
    CliError::new(code, error.to_string())
}

/// The backend fields every JSON result carries.
fn backend_value(backend: &Backend, res: u32) -> Value {
    json!({
        "backend": backend.name,
        "device": backend.device,
        "fallback": backend.fallback,
        "note": backend.note,
        "res": res,
        "voxels": u64::from(res).pow(3),
    })
}

/// The backend sentence every text result carries.
fn backend_text(backend: &Backend, res: u32) -> String {
    let mut text = format!("{}^3 on {} ({})", res, backend.name, backend.device);
    if let Some(note) = &backend.note {
        text.push_str("; ");
        text.push_str(note);
    }
    text
}
