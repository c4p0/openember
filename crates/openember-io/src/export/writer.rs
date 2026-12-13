//! Writes one [`Frame`] in the chosen format.

use std::path::Path;

use super::{ExportFailure, ExportSettings, Format, Frame, exr};
use crate::{write_rgba_png, write_vdb};

/// Extension of one format.
pub fn extension(format: Format) -> &'static str {
    super::manifest::extension_of(format)
}

/// Writes one frame. A flipbook is written once, from every frame.
pub fn write_frame(
    settings: &ExportSettings,
    frame: &Frame,
    path: &Path,
) -> Result<(), ExportFailure> {
    match settings.format {
        Format::Png => write_rgba_png(path, frame.width, frame.height, &frame.rgba8)?,
        Format::Exr => {
            let rgba = linear(frame);
            exr::write_exr_rgba_with_depth(
                path,
                frame.width,
                frame.height,
                &rgba,
                settings.bit_depth,
            )?;
        }
        Format::ExrLayers => {
            let Some(layers) = frame.layers.as_ref() else {
                return Err(ExportFailure::Frames(
                    "a multi-layer EXR frame needs its layers".to_string(),
                ));
            };
            exr::write_exr_layers(path, frame.width, frame.height, layers)?;
        }
        Format::Vdb => {
            let (Some(volume), Some(grid)) = (frame.volume.as_ref(), frame.grid.as_ref()) else {
                return Err(ExportFailure::Frames(
                    "a VDB frame needs a volume and its grid".to_string(),
                ));
            };
            write_vdb(path, grid, volume)?;
        }
        Format::Flipbook => {
            return Err(ExportFailure::Frames(
                "a flipbook is written from every frame at the end of the run".to_string(),
            ));
        }
        Format::Gif => {
            return Err(ExportFailure::Frames(
                "a GIF is written from every frame at the end of the run".to_string(),
            ));
        }
        Format::Mp4 => {
            return Err(ExportFailure::Frames(
                "an MP4 is written from every frame at the end of the run".to_string(),
            ));
        }
    }
    Ok(())
}

/// Linear floats of a frame. Display bytes are raised with display gamma 2.2.
fn linear(frame: &Frame) -> Vec<f32> {
    if let Some(values) = &frame.rgba32 {
        return values.clone();
    }
    let mut out = Vec::with_capacity(frame.rgba8.len());
    for (index, &byte) in frame.rgba8.iter().enumerate() {
        if index % 4 == 3 {
            out.push(byte as f32 / 255.0);
        } else {
            out.push((byte as f32 / 255.0).powf(2.2));
        }
    }
    out
}
