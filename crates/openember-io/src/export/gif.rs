//! One looping GIF of every frame, plus a JSON sidecar.
//!
//! The whole run shares one 256-colour palette: a 6x6x6 cube for colour and a
//! 40-step grey ramp, which suits smoke. There is no dithering, so every pixel
//! is exactly the palette entry it maps to.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::{ExportFailure, ExportSettings, naming};
use crate::export::manifest;

/// Steps per channel of the colour cube.
const CUBE: u8 = 6;
/// Grey ramp entries above the cube.
const GREYS: u32 = 40;
/// Palette colours used by the cube.
const CUBE_COLOURS: u32 = (CUBE as u32).pow(3);

/// A sidecar written next to the GIF.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sidecar {
    /// File name of the GIF.
    pub gif: String,
    /// Frames in the file.
    pub frames: u32,
    /// Frames per second.
    pub fps: u32,
    /// Render pass.
    pub pass: String,
    /// First frame of the range.
    pub start: u32,
    /// Last frame of the range.
    pub end: u32,
    /// Frame width.
    pub width: u32,
    /// Frame height.
    pub height: u32,
    /// Loop count: `0` means forever.
    pub loop_count: u16,
    /// Palette description.
    pub palette: String,
    /// One checksum per frame, in order.
    pub checksums: Vec<FrameChecksum>,
}

/// The checksum of one frame's RGBA bytes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FrameChecksum {
    /// Scene frame number.
    pub frame: u32,
    /// Number of the frame inside the file, from 0.
    pub index: u32,
    /// FNV-1a 64 of the RGBA bytes, as 16 hex characters.
    pub checksum: String,
}

/// The shared palette: 216 cube colours then a 40-step grey ramp.
pub fn palette() -> Vec<u8> {
    let mut out = Vec::with_capacity(256 * 3);
    let step = 255 / (CUBE as u32 - 1);
    for r in 0..CUBE as u32 {
        for g in 0..CUBE as u32 {
            for b in 0..CUBE as u32 {
                out.push((r * step) as u8);
                out.push((g * step) as u8);
                out.push((b * step) as u8);
            }
        }
    }
    for index in 0..GREYS {
        let level = (index * 255 / (GREYS - 1)) as u8;
        out.extend_from_slice(&[level, level, level]);
    }
    out
}

/// The palette index of one colour, with no dithering.
pub fn index_of(r: u8, g: u8, b: u8) -> u8 {
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    if high - low < 16 {
        // Near grey: use the ramp, which is finer than six steps.
        let level = (r as u32 + g as u32 + b as u32) / 3;
        let slot = level * (GREYS - 1) / 255;
        return (CUBE_COLOURS + slot.min(GREYS - 1)) as u8;
    }
    let step = 255 / (CUBE as u32 - 1);
    let quant = |value: u8| ((value as u32 + step / 2) / step).min(CUBE as u32 - 1);
    let (r, g, b) = (quant(r), quant(g), quant(b));
    (r * CUBE as u32 * CUBE as u32 + g * CUBE as u32 + b) as u8
}

/// Turns one RGBA frame into palette indices. Fully transparent pixels become
/// the first cube entry; the GIF is opaque, as the pass renders it.
pub fn indices(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| index_of(pixel[0], pixel[1], pixel[2]))
        .collect()
}

/// Writes the GIF and its sidecar. Returns both paths.
pub fn write(
    settings: &ExportSettings,
    numbers: &[u32],
    frames: &[Vec<u8>],
    folder: &Path,
) -> Result<(PathBuf, PathBuf), ExportFailure> {
    if frames.is_empty() {
        return Err(ExportFailure::Settings(
            "a GIF needs at least one frame".to_string(),
        ));
    }
    let first = numbers.first().copied().unwrap_or(settings.start);
    let name = naming::file_name(&settings.pattern, &settings.name, first, "gif");
    let gif_path = folder.join(&name);

    let file = std::fs::File::create(&gif_path).map_err(|source| ExportFailure::Write {
        path: gif_path.clone(),
        source,
    })?;
    let mut encoder = gif::Encoder::new(
        std::io::BufWriter::new(file),
        settings.width as u16,
        settings.height as u16,
        &palette(),
    )
    .map_err(|error| ExportFailure::Settings(format!("cannot start the GIF: {error}")))?;
    encoder
        .set_repeat(gif::Repeat::Infinite)
        .map_err(|error| ExportFailure::Settings(format!("cannot set the GIF loop: {error}")))?;

    let delay = (100 / settings.fps.max(1)).clamp(2, 100) as u16;
    let mut checksums = Vec::with_capacity(frames.len());
    for (index, rgba) in frames.iter().enumerate() {
        let expected = settings.width as usize * settings.height as usize * 4;
        if rgba.len() != expected {
            return Err(ExportFailure::Frames(format!(
                "frame {index} has {} bytes, expected {expected}",
                rgba.len()
            )));
        }
        let frame = gif::Frame {
            width: settings.width as u16,
            height: settings.height as u16,
            delay,
            buffer: indices(rgba).into(),
            ..gif::Frame::default()
        };
        encoder.write_frame(&frame).map_err(|error| {
            ExportFailure::Settings(format!("cannot write frame {index}: {error}"))
        })?;
        checksums.push(FrameChecksum {
            frame: numbers.get(index).copied().unwrap_or(settings.start),
            index: index as u32,
            checksum: manifest::checksum(rgba),
        });
    }
    drop(encoder);

    let sidecar = Sidecar {
        gif: name.clone(),
        frames: frames.len() as u32,
        fps: settings.fps.max(1),
        pass: settings.pass.clone(),
        start: settings.start,
        end: settings.end,
        width: settings.width,
        height: settings.height,
        loop_count: 0,
        palette: "6x6x6 colour cube plus a 40-step grey ramp, no dithering".to_string(),
        checksums,
    };
    let sidecar_path = folder.join(naming::with_extension(&name, "json"));
    let text = serde_json::to_string_pretty(&sidecar)
        .map_err(|error| ExportFailure::Settings(error.to_string()))?;
    std::fs::write(&sidecar_path, text).map_err(|source| ExportFailure::Write {
        path: sidecar_path.clone(),
        source,
    })?;
    Ok((gif_path, sidecar_path))
}
