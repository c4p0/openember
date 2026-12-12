//! `new`, `preset list` and `preset apply`, plus the embedded preset text.

use std::path::PathBuf;

use openember_core::SimParams;
use openember_io::{PRESET_NAMES, SCENE_VERSION, Scene, SceneRender, parse_scene, save_scene};
use serde_json::json;

use crate::CliError;
use crate::parse::Parsed;

use super::{Output, export_error};

/// Writes a default scene for a preset.
pub fn new(parsed: &Parsed) -> Result<Output, CliError> {
    let path = PathBuf::from(parsed.arg(0).unwrap_or("scene.json"));
    let preset = parsed.flag("--preset").unwrap_or("plume");
    if !PRESET_NAMES.contains(&preset) {
        return Err(CliError::new(
            "unknown_preset",
            format!(
                "unknown preset {preset:?}; expected one of {}",
                PRESET_NAMES.join(", ")
            ),
        ));
    }
    let scene = preset_text(preset)
        .and_then(|text| parse_scene(text).ok())
        .unwrap_or_else(|| Scene::new(preset, &SimParams::default(), SceneRender::default()));
    save_scene(&path, &scene).map_err(export_error)?;
    let text = format!("wrote default {} scene to {}", preset, path.display());
    Ok(Output {
        text,
        value: json!({
            "path": path,
            "preset": preset,
            "version": SCENE_VERSION,
        }),
    })
}

/// Lists the embedded presets.
pub fn preset_list() -> Result<Output, CliError> {
    let names: Vec<serde_json::Value> = PRESET_NAMES.iter().map(|name| json!(name)).collect();
    Ok(Output {
        text: format!(
            "presets: {} (embedded, no files needed)",
            PRESET_NAMES.join(", ")
        ),
        value: json!({ "presets": names, "count": names.len() }),
    })
}

/// Applies an embedded preset to a scene file.
pub fn preset_apply(parsed: &Parsed) -> Result<Output, CliError> {
    let name = parsed.arg(0).unwrap_or("plume");
    let text = preset_text(name).ok_or_else(|| {
        CliError::new(
            "unknown_preset",
            format!(
                "unknown preset {name:?}; expected one of {}",
                PRESET_NAMES.join(", ")
            ),
        )
    })?;
    let scene = parse_scene(text).map_err(export_error)?;
    let out = PathBuf::from(parsed.flag("--out").unwrap_or("scene.json"));
    save_scene(&out, &scene).map_err(export_error)?;
    Ok(Output {
        text: format!("wrote preset {name} to {}", out.display()),
        value: json!({ "path": out, "preset": name, "version": SCENE_VERSION }),
    })
}

/// One embedded preset as a scene, for the MCP server's current scene.
pub fn preset_scene(name: &str) -> Option<Scene> {
    preset_text(name).and_then(|text| parse_scene(text).ok())
}

/// Presets are embedded so `preset apply` works from any directory.
fn preset_text(name: &str) -> Option<&'static str> {
    match name {
        "plume" => Some(include_str!("../../../../presets/plume.json")),
        "explosion" => Some(include_str!("../../../../presets/explosion.json")),
        "candle" => Some(include_str!("../../../../presets/candle.json")),
        "chimney" => Some(include_str!("../../../../presets/chimney.json")),
        _ => None,
    }
}
