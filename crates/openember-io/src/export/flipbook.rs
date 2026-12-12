//! One PNG atlas of every frame, plus a JSON sidecar.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::{ExportFailure, ExportSettings, naming};
use crate::{ExportError, write_rgba_png};

/// The sidecar next to the atlas.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sidecar {
    /// Width of one frame.
    pub frame_width: u32,
    /// Height of one frame.
    pub frame_height: u32,
    /// Frames in the atlas.
    pub count: u32,
    /// Columns of frames.
    pub columns: u32,
    /// Rows of frames.
    pub rows: u32,
    /// File name of the atlas.
    pub atlas: String,
    /// First frame of the range.
    pub start: u32,
    /// Last frame of the range.
    pub end: u32,
    /// Frames to skip between two cells.
    pub step: u32,
    /// Render pass.
    pub pass: String,
}

/// Writes the atlas and its sidecar. Returns both paths.
pub fn write(
    settings: &ExportSettings,
    numbers: &[u32],
    tiles: &[Vec<u8>],
    folder: &Path,
) -> Result<(PathBuf, PathBuf), ExportFailure> {
    if tiles.len() > (settings.columns * settings.rows) as usize {
        return Err(ExportFailure::Settings(format!(
            "{} frames do not fit a {}x{} flipbook",
            tiles.len(),
            settings.columns,
            settings.rows
        )));
    }
    let pixels = atlas(
        tiles,
        settings.width,
        settings.height,
        settings.columns,
        settings.rows,
    )?;
    let first = numbers.first().copied().unwrap_or(settings.start);
    let name = naming::file_name(&settings.pattern, &settings.name, first, "png");
    let atlas_path = folder.join(&name);
    write_rgba_png(
        &atlas_path,
        settings.width * settings.columns,
        settings.height * settings.rows,
        &pixels,
    )?;

    let sidecar = Sidecar {
        frame_width: settings.width,
        frame_height: settings.height,
        count: tiles.len() as u32,
        columns: settings.columns,
        rows: settings.rows,
        atlas: name.clone(),
        start: settings.start,
        end: settings.end,
        step: settings.step,
        pass: settings.pass.clone(),
    };
    let sidecar_path = folder.join(naming::with_extension(&name, "json"));
    let text = serde_json::to_string_pretty(&sidecar)
        .map_err(|error| ExportFailure::Settings(error.to_string()))?;
    std::fs::write(&sidecar_path, text).map_err(|source| ExportFailure::Write {
        path: sidecar_path.clone(),
        source,
    })?;
    Ok((atlas_path, sidecar_path))
}

/// Lays frames into one RGBA buffer, row by row from the top. Cells without a
/// frame stay transparent black.
pub fn atlas(
    tiles: &[Vec<u8>],
    width: u32,
    height: u32,
    columns: u32,
    rows: u32,
) -> Result<Vec<u8>, ExportFailure> {
    let tile_len = width as usize * height as usize * 4;
    let atlas_width = width as usize * columns as usize;
    let atlas_height = height as usize * rows as usize;
    let mut out = vec![0u8; atlas_width * atlas_height * 4];
    for (index, tile) in tiles.iter().enumerate() {
        if tile.len() != tile_len {
            return Err(ExportError::ImageSize {
                expected: tile_len,
                found: tile.len(),
            }
            .into());
        }
        let column = index % columns as usize;
        let row = index / columns as usize;
        let origin_x = column * width as usize;
        let origin_y = row * height as usize;
        for y in 0..height as usize {
            let target = ((origin_y + y) * atlas_width + origin_x) * 4;
            let source = y * width as usize * 4;
            out[target..target + width as usize * 4]
                .copy_from_slice(&tile[source..source + width as usize * 4]);
        }
    }
    Ok(out)
}
