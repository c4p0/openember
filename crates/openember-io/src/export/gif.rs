//! One looping GIF of every frame, plus a JSON sidecar.
//!
//! The whole run shares one 256-colour palette, built with **median cut** from
//! the pixels of the shot itself: the colour space is split along its widest
//! channel at the median until there are 256 boxes, and each box becomes the
//! average of its colours. There is no dithering, so every pixel is exactly the
//! palette entry it maps to. A grey ramp fills the palette only when the shot
//! has fewer than 256 colours of its own.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::{ExportFailure, ExportSettings, naming};
use crate::export::manifest;

/// Steps per channel of the fallback colour cube.
const CUBE: u8 = 6;
/// Grey ramp entries above the cube.
const GREYS: u32 = 40;
/// Palette colours used by the cube.
const CUBE_COLOURS: u32 = (CUBE as u32).pow(3);
/// Bits kept per channel when the histogram is built.
const BITS: u32 = 5;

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
    /// How many colours the palette holds.
    pub palette_colours: u32,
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

/// The fallback palette: 216 cube colours then a 40-step grey ramp.
///
/// Used only when the shot has fewer colours than the palette can hold, so the
/// grey ramp describes smoke more finely than the cube.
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

/// The palette index of one colour in the fallback palette, without dithering.
pub fn index_of(r: u8, g: u8, b: u8) -> u8 {
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    if high - low < 16 {
        let level = (r as u32 + g as u32 + b as u32) / 3;
        let slot = level * (GREYS - 1) / 255;
        return (CUBE_COLOURS + slot.min(GREYS - 1)) as u8;
    }
    let step = 255 / (CUBE as u32 - 1);
    let quant = |value: u8| ((value as u32 + step / 2) / step).min(CUBE as u32 - 1);
    let (r, g, b) = (quant(r), quant(g), quant(b));
    (r * CUBE as u32 * CUBE as u32 + g * CUBE as u32 + b) as u8
}

/// One histogram bin: the colours that quantise into it.
#[derive(Clone, Copy)]
struct Bin {
    key: u32,
    count: u64,
    r: u64,
    g: u64,
    b: u64,
}

fn bin_key(r: u8, g: u8, b: u8) -> u32 {
    let shift = 8 - BITS;
    (((r >> shift) as u32) << (2 * BITS)) | (((g >> shift) as u32) << BITS) | ((b >> shift) as u32)
}

/// A median-cut palette of at most 256 colours, built from every frame.
///
/// The palette is padded with a grey ramp when the shot has fewer colours than
/// that, so a mostly grey scene keeps fine steps in its smoke.
pub fn median_cut(frames: &[Vec<u8>]) -> Vec<u8> {
    let mut bins: std::collections::HashMap<u32, Bin> = std::collections::HashMap::new();
    for rgba in frames {
        for pixel in rgba.as_chunks::<4>().0 {
            let key = bin_key(pixel[0], pixel[1], pixel[2]);
            let entry = bins.entry(key).or_insert(Bin {
                key,
                count: 0,
                r: 0,
                g: 0,
                b: 0,
            });
            entry.count += 1;
            entry.r += pixel[0] as u64;
            entry.g += pixel[1] as u64;
            entry.b += pixel[2] as u64;
        }
    }
    let mut items: Vec<Bin> = bins.into_values().collect();
    items.sort_by_key(|bin| bin.key);
    let mut boxes: Vec<Vec<Bin>> = vec![items];
    while boxes.len() < 256 {
        let Some(index) = widest(&boxes) else {
            break;
        };
        let mut split = boxes.remove(index);
        let axis = widest_axis(&split);
        split.sort_by_key(|bin| channel(bin.key, axis));
        let total: u64 = split.iter().map(|bin| bin.count).sum();
        let mut seen = 0;
        let mut cut = split.len() / 2;
        for (position, bin) in split.iter().enumerate() {
            seen += bin.count;
            if seen * 2 >= total {
                cut = (position + 1).min(split.len() - 1).max(1);
                break;
            }
        }
        let right = split.split_off(cut);
        if split.is_empty() || right.is_empty() {
            boxes.push(split);
            break;
        }
        boxes.push(split);
        boxes.push(right);
    }
    let mut out = Vec::with_capacity(256 * 3);
    for group in &boxes {
        let (mut count, mut r, mut g, mut b) = (0u64, 0u64, 0u64, 0u64);
        for bin in group {
            count += bin.count;
            r += bin.r;
            g += bin.g;
            b += bin.b;
        }
        if count == 0 {
            continue;
        }
        out.push((r / count) as u8);
        out.push((g / count) as u8);
        out.push((b / count) as u8);
    }
    // Pad with a grey ramp: smoke stays smooth when the shot is short of
    // colours.
    let mut level = 0u32;
    while out.len() < 256 * 3 {
        let grey = (level * 255 / (256 - 1)) as u8;
        out.extend_from_slice(&[grey, grey, grey]);
        level += 1;
    }
    out
}

fn channel(key: u32, axis: usize) -> u32 {
    match axis {
        0 => (key >> (2 * BITS)) & ((1 << BITS) - 1),
        1 => (key >> BITS) & ((1 << BITS) - 1),
        _ => key & ((1 << BITS) - 1),
    }
}

fn widest_axis(group: &[Bin]) -> usize {
    let mut best = (0usize, 0u32);
    for axis in 0..3 {
        let low = group
            .iter()
            .map(|bin| channel(bin.key, axis))
            .min()
            .unwrap_or(0);
        let high = group
            .iter()
            .map(|bin| channel(bin.key, axis))
            .max()
            .unwrap_or(0);
        if high - low > best.1 {
            best = (axis, high - low);
        }
    }
    best.0
}

/// The index of the box with the widest colour spread, or None when no box can
/// be split any more.
fn widest(boxes: &[Vec<Bin>]) -> Option<usize> {
    let mut best: Option<(usize, u32)> = None;
    for (index, group) in boxes.iter().enumerate() {
        if group.len() < 2 {
            continue;
        }
        let axis = widest_axis(group);
        let low = group
            .iter()
            .map(|bin| channel(bin.key, axis))
            .min()
            .unwrap_or(0);
        let high = group
            .iter()
            .map(|bin| channel(bin.key, axis))
            .max()
            .unwrap_or(0);
        if high - low == 0 {
            continue;
        }
        if best.is_none_or(|(_, spread)| high - low > spread) {
            best = Some((index, high - low));
        }
    }
    best.map(|(index, _)| index)
}

/// A 32x32x32 lookup of the nearest palette entry, so one pixel costs one
/// array read and not 256 distance tests.
pub fn lookup(palette: &[u8]) -> Vec<u8> {
    let count = (palette.len() / 3).min(256);
    let mut table = vec![0u8; 32 * 32 * 32];
    for r in 0..32u32 {
        for g in 0..32u32 {
            for b in 0..32u32 {
                let (pr, pg, pb) = (
                    (r * 255 / 31) as i32,
                    (g * 255 / 31) as i32,
                    (b * 255 / 31) as i32,
                );
                let mut best = (0u8, i32::MAX);
                for index in 0..count {
                    let dr = palette[index * 3] as i32 - pr;
                    let dg = palette[index * 3 + 1] as i32 - pg;
                    let db = palette[index * 3 + 2] as i32 - pb;
                    let distance = dr * dr + dg * dg + db * db;
                    if distance < best.1 {
                        best = (index as u8, distance);
                    }
                }
                table[(r * 1024 + g * 32 + b) as usize] = best.0;
            }
        }
    }
    table
}

/// Turns one RGBA frame into palette indices through [`lookup`].
pub fn indices(rgba: &[u8], table: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| {
            let (r, g, b) = (pixel[0] >> 3, pixel[1] >> 3, pixel[2] >> 3);
            table[r as usize * 1024 + g as usize * 32 + b as usize]
        })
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

    let palette = median_cut(frames);
    let table = lookup(&palette);
    let file = std::fs::File::create(&gif_path).map_err(|source| ExportFailure::Write {
        path: gif_path.clone(),
        source,
    })?;
    let mut encoder = gif::Encoder::new(
        std::io::BufWriter::new(file),
        settings.width as u16,
        settings.height as u16,
        &palette,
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
            buffer: indices(rgba, &table).into(),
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
    // A drop would hide a full disk, so the trailer is written and flushed here.
    encoder
        .into_inner()
        .map_err(std::io::Error::other)
        .and_then(|mut file| std::io::Write::flush(&mut file))
        .map_err(|source| ExportFailure::Write {
            path: gif_path.clone(),
            source,
        })?;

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
        palette: "median cut from the frames, 256 colours, no dithering".to_string(),
        palette_colours: (palette.len() / 3) as u32,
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
