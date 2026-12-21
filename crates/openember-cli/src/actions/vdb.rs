//! `vdb`: read density and temperature from an OpenVDB file, or write a
//! volume JSON file to OpenVDB.
//!
//! `vdb read <file.vdb> [--out volume.json]` decodes both float grids and
//! prints their metadata and statistics. With `--out`, the decoded volume is
//! saved as `{size, cell_size, density, temperature}`, which `vdb write` reads
//! back. `vdb write <volume.json> --out <file.vdb>` writes an OpenVDB file.

use std::path::{Path, PathBuf};

use openember_core::{Grid, Volume};
use openember_io::{VdbGridInfo, VdbVolume, read_vdb, write_vdb};
use serde_json::{Value, json};

use crate::CliError;
use crate::parse::Parsed;

use super::{Output, export_error};

/// Runs the `vdb` command.
pub fn vdb(parsed: &Parsed) -> Result<Output, CliError> {
    let action = parsed
        .arg(0)
        .ok_or_else(|| CliError::usage("vdb needs an action: read or write"))?;
    let path = PathBuf::from(
        parsed
            .arg(1)
            .ok_or_else(|| CliError::usage("vdb needs a file path"))?,
    );
    match action {
        "read" => read_command(parsed, &path),
        "write" => write_command(parsed, &path),
        other => Err(CliError::usage(format!(
            "unknown vdb action {other:?}; expected \"read\" or \"write\""
        ))),
    }
}

fn read_command(parsed: &Parsed, path: &Path) -> Result<Output, CliError> {
    let decoded = read_vdb(path).map_err(export_error)?;
    let bytes = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    let out = parsed.flag("--out").map(PathBuf::from);
    if let Some(out) = &out {
        let value = volume_json(&decoded.grid, &decoded.volume);
        let text = serde_json::to_string(&value)
            .map_err(|error| CliError::new("vdb", error.to_string()))?;
        write_text(out, &text)?;
    }
    let mut value = json!({
        "file": path,
        "bytes": bytes,
        "grid": { "size": decoded.grid.size, "cell_size": decoded.grid.cell_size },
        "grids": grid_list(&decoded),
        "density": field_stats(&decoded.volume.density),
        "temperature": if decoded.temperature.is_some() {
            Value::Object(field_stats(&decoded.volume.temperature))
        } else {
            Value::Null
        },
        "other_grids": decoded.other_grids,
    });
    if let Some(out) = &out {
        value["out"] = json!(out);
    }
    let text = format!(
        "{}: {}x{}x{} cells, cell size {:.6}, density {:.4}..{:.4}, {}; wrote {}",
        path.display(),
        decoded.grid.size[0],
        decoded.grid.size[1],
        decoded.grid.size[2],
        decoded.grid.cell_size,
        min_max(&decoded.volume.density).0,
        min_max(&decoded.volume.density).1,
        grid_list_text(&decoded),
        out.as_deref().map_or("no volume JSON".to_string(), |out| {
            format!("volume JSON to {}", out.display())
        })
    );
    Ok(Output { text, value })
}

fn write_command(parsed: &Parsed, path: &Path) -> Result<Output, CliError> {
    let out = PathBuf::from(
        parsed
            .flag("--out")
            .ok_or_else(|| CliError::usage("vdb write needs --out <file.vdb>"))?,
    );
    let text = std::fs::read_to_string(path).map_err(|error| CliError::io(path, error))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| {
        CliError::new(
            "vdb",
            format!("volume JSON {} is invalid: {error}", path.display()),
        )
    })?;
    let (grid, volume) = parse_volume_json(&value)?;
    write_vdb(&out, &grid, &volume).map_err(export_error)?;
    let bytes = std::fs::metadata(&out).map(|meta| meta.len()).unwrap_or(0);
    let density = min_max(&volume.density);
    let temperature = min_max(&volume.temperature);
    let value = json!({
        "in": path,
        "out": out,
        "bytes": bytes,
        "grid": { "size": grid.size, "cell_size": grid.cell_size },
        "grids": ["density", "temperature"],
        "density": field_stats(&volume.density),
        "temperature": field_stats(&volume.temperature),
    });
    let text = format!(
        "wrote {} bytes to {}: {}x{}x{} cells, cell size {:.6}, density {:.4}..{:.4}, temperature {:.4}..{:.4}",
        bytes,
        out.display(),
        grid.size[0],
        grid.size[1],
        grid.size[2],
        grid.cell_size,
        density.0,
        density.1,
        temperature.0,
        temperature.1
    );
    Ok(Output { text, value })
}

/// The volume JSON schema `vdb read --out` writes and `vdb write` reads.
fn volume_json(grid: &Grid, volume: &Volume) -> Value {
    json!({
        "size": grid.size,
        "cell_size": grid.cell_size,
        "density": volume.density,
        "temperature": volume.temperature,
    })
}

fn parse_volume_json(value: &Value) -> Result<(Grid, Volume), CliError> {
    let size: [u32; 3] = serde_json::from_value(
        value
            .get("size")
            .cloned()
            .ok_or_else(|| CliError::new("vdb", "volume JSON needs a \"size\" array"))?,
    )
    .map_err(|_| CliError::new("vdb", "volume JSON \"size\" must be three whole numbers"))?;
    if size.contains(&0) {
        return Err(CliError::new(
            "vdb",
            format!("volume JSON size {size:?} has a zero axis"),
        ));
    }
    let cell_size: f32 = serde_json::from_value(
        value
            .get("cell_size")
            .cloned()
            .ok_or_else(|| CliError::new("vdb", "volume JSON needs \"cell_size\""))?,
    )
    .map_err(|_| CliError::new("vdb", "volume JSON \"cell_size\" must be a number"))?;
    if !cell_size.is_finite() || cell_size <= 0.0 {
        return Err(CliError::new(
            "vdb",
            format!("volume JSON cell_size {cell_size} must be positive"),
        ));
    }
    let grid = Grid { size, cell_size };
    let cells = grid.cell_count();
    let values = |name: &str| -> Result<Vec<f32>, CliError> {
        let values: Vec<f32> =
            serde_json::from_value(value.get(name).cloned().ok_or_else(|| {
                CliError::new("vdb", format!("volume JSON needs a \"{name}\" array"))
            })?)
            .map_err(|_| {
                CliError::new(
                    "vdb",
                    format!("volume JSON \"{name}\" must be an array of numbers"),
                )
            })?;
        if values.len() != cells {
            return Err(CliError::new(
                "vdb",
                format!(
                    "volume JSON \"{name}\" has {} values; size {size:?} needs {cells}",
                    values.len()
                ),
            ));
        }
        if !values.iter().all(|value| value.is_finite()) {
            return Err(CliError::new(
                "vdb",
                format!("volume JSON \"{name}\" holds a value that is not finite"),
            ));
        }
        Ok(values)
    };
    let density = values("density")?;
    let temperature = values("temperature")?;
    let volume = Volume {
        density,
        temperature,
        velocity: vec![[0.0; 3]; cells],
    };
    Ok((grid, volume))
}

fn grid_info(info: &VdbGridInfo) -> Value {
    json!({
        "name": info.name,
        "class": info.grid_class,
        "type": info.grid_type,
        "active_voxels": info.active_voxels,
        "background": info.background,
        "bbox_min": info.bbox_min,
        "bbox_max": info.bbox_max,
    })
}

fn grid_list(decoded: &VdbVolume) -> Vec<Value> {
    let mut grids = vec![grid_info(&decoded.density)];
    if let Some(temperature) = &decoded.temperature {
        grids.push(grid_info(temperature));
    }
    grids
}

fn grid_list_text(decoded: &VdbVolume) -> String {
    let mut parts = vec![format!(
        "density ({}, {} active voxels)",
        decoded.density.grid_class, decoded.density.active_voxels
    )];
    if let Some(temperature) = &decoded.temperature {
        parts.push(format!(
            "temperature ({}, {} active voxels)",
            temperature.grid_class, temperature.active_voxels
        ));
    }
    if !decoded.other_grids.is_empty() {
        parts.push(format!(
            "other grids not decoded: {}",
            decoded.other_grids.join(", ")
        ));
    }
    parts.join("; ")
}

fn min_max(values: &[f32]) -> (f32, f32) {
    let min = values.iter().copied().fold(f32::INFINITY, f32::min);
    let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if values.is_empty() {
        (0.0, 0.0)
    } else {
        (min, max)
    }
}

fn field_stats(values: &[f32]) -> serde_json::Map<String, Value> {
    let (min, max) = min_max(values);
    let nonzero = values.iter().filter(|value| **value != 0.0).count();
    let mut map = serde_json::Map::new();
    map.insert("min".to_owned(), json!(min));
    map.insert("max".to_owned(), json!(max));
    map.insert("nonzero".to_owned(), json!(nonzero));
    map.insert("cells".to_owned(), json!(values.len()));
    map
}

fn write_text(path: &Path, text: &str) -> Result<(), CliError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| CliError::io(parent, error))?;
    }
    std::fs::write(path, text).map_err(|error| CliError::io(path, error))
}
