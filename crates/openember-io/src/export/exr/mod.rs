//! A minimal OpenEXR writer and reader for one linear RGBA float image.
//!
//! The file is a single-part scanline image with `FLOAT` channels, no
//! compression and no tone map, so a value in the scene goes to disk as it was.
//! Channels are stored in the alphabetical order the format asks for: A, B, G, R.

use std::path::Path;

pub mod layers;
pub mod read;

pub use layers::{Layer, read_exr_layers, write_exr_layers};
pub use read::read_exr_rgba;

use super::frames::ExportFailure;
use crate::ExportError;

/// Magic of an OpenEXR file.
const MAGIC: u32 = 0x0131_2f76;
/// Version 2, one part, scanline image.
const VERSION: u32 = 2;
/// Pixel type of a 32-bit float channel.
const PIXEL_FLOAT: i32 = 2;
/// No compression.
const NO_COMPRESSION: u8 = 0;
/// Channel order of this writer.
const CHANNELS: [&str; 4] = ["A", "B", "G", "R"];

/// Pixel type of a 16-bit half channel.
const PIXEL_HALF: i32 = 1;

/// Writes linear RGBA floats as one EXR file, 16 or 32 bits a channel.
///
/// A 16-bit file rounds every value to the nearest half float, which halves the
/// file and keeps a little over three decimal digits of range.
pub fn write_exr_rgba_with_depth(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[f32],
    bit_depth: u32,
) -> Result<(), ExportFailure> {
    if bit_depth != 16 {
        return write_exr_rgba(path, width, height, rgba);
    }
    let expected = width as usize * height as usize * 4;
    if rgba.len() != expected {
        return Err(ExportError::ImageSize {
            expected,
            found: rgba.len(),
        }
        .into());
    }
    if width == 0 || height == 0 {
        return Err(ExportFailure::Settings(
            "the image size has a zero side".into(),
        ));
    }
    let bytes = encode_half(width, height, rgba)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|source| ExportFailure::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(path, &bytes).map_err(|source| ExportFailure::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// The nearest half float of `value`, as its bits.
pub fn to_half(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    let mantissa = bits & 0x7f_ffff;
    if exponent <= 0 {
        // Zero, or too small for a half: flush to zero.
        return sign;
    }
    if exponent >= 31 {
        // Too large for a half: infinity with the sign kept.
        return sign | 0x7c00;
    }
    // Round to nearest, ties away from zero.
    let rounded = mantissa + 0x1000;
    let mut exponent = exponent;
    let mut mantissa = rounded >> 13;
    if mantissa == 0x400 {
        mantissa = 0;
        exponent += 1;
        if exponent >= 31 {
            return sign | 0x7c00;
        }
    }
    sign | ((exponent as u16) << 10) | (mantissa as u16 & 0x3ff)
}

/// Builds a 16-bit file in memory.
pub fn encode_half(width: u32, height: u32, rgba: &[f32]) -> Result<Vec<u8>, ExportFailure> {
    let header = header_with(width, height, PIXEL_HALF);
    let scanline_bytes = width as usize * CHANNELS.len() * 2;
    let table_start = 8 + header.len();
    let block_start = table_start + height as usize * 8;
    let block_size = 4 + scanline_bytes;
    let mut out = Vec::with_capacity(block_start + height as usize * block_size);
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&header);
    for y in 0..height as usize {
        let offset = (block_start + y * block_size) as u64;
        out.extend_from_slice(&offset.to_le_bytes());
    }
    for y in 0..height as usize {
        out.extend_from_slice(&(y as i32).to_le_bytes());
        for channel in CHANNELS {
            let slot = match channel {
                "R" => 0,
                "G" => 1,
                "B" => 2,
                _ => 3,
            };
            for x in 0..width as usize {
                let value = rgba[(y * width as usize + x) * 4 + slot];
                out.extend_from_slice(&to_half(value).to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// Writes linear RGBA floats as one EXR file.
pub fn write_exr_rgba(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[f32],
) -> Result<(), ExportFailure> {
    let expected = width as usize * height as usize * 4;
    if rgba.len() != expected {
        return Err(ExportError::ImageSize {
            expected,
            found: rgba.len(),
        }
        .into());
    }
    if width == 0 || height == 0 {
        return Err(ExportFailure::Settings(
            "the image size has a zero side".into(),
        ));
    }
    let bytes = encode(width, height, rgba)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|source| ExportFailure::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(path, &bytes).map_err(|source| ExportFailure::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Builds the file in memory.
pub fn encode(width: u32, height: u32, rgba: &[f32]) -> Result<Vec<u8>, ExportFailure> {
    let header = header(width, height);
    let scanline_bytes = width as usize * CHANNELS.len() * 4;
    let table_start = 8 + header.len();
    let block_start = table_start + height as usize * 8;
    let block_size = 4 + scanline_bytes;

    let mut out = Vec::with_capacity(block_start + height as usize * block_size);
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&header);
    for y in 0..height as usize {
        let offset = (block_start + y * block_size) as u64;
        out.extend_from_slice(&offset.to_le_bytes());
    }
    for y in 0..height as usize {
        out.extend_from_slice(&(y as i32).to_le_bytes());
        for channel in CHANNELS {
            let slot = match channel {
                "R" => 0,
                "G" => 1,
                "B" => 2,
                _ => 3,
            };
            for x in 0..width as usize {
                let value = rgba[(y * width as usize + x) * 4 + slot];
                out.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// The header: attributes, then the empty name that ends the list.
fn header(width: u32, height: u32) -> Vec<u8> {
    header_with(width, height, PIXEL_FLOAT)
}

fn header_with(width: u32, height: u32, pixel_type: i32) -> Vec<u8> {
    let mut out = Vec::new();
    attribute(&mut out, "channels", "chlist", &channel_list(pixel_type));
    attribute(&mut out, "compression", "compression", &[NO_COMPRESSION]);
    let window = box2i(width, height);
    attribute(&mut out, "dataWindow", "box2i", &window);
    attribute(&mut out, "displayWindow", "box2i", &window);
    attribute(&mut out, "lineOrder", "lineOrder", &[0]);
    attribute(&mut out, "pixelAspectRatio", "float", &1.0f32.to_le_bytes());
    let mut centre = Vec::new();
    centre.extend_from_slice(&0.0f32.to_le_bytes());
    centre.extend_from_slice(&0.0f32.to_le_bytes());
    attribute(&mut out, "screenWindowCenter", "v2f", &centre);
    attribute(
        &mut out,
        "screenWindowWidth",
        "float",
        &1.0f32.to_le_bytes(),
    );
    out.push(0);
    out
}

fn channel_list(pixel_type: i32) -> Vec<u8> {
    let mut out = Vec::new();
    for name in CHANNELS {
        out.extend_from_slice(name.as_bytes());
        out.push(0);
        out.extend_from_slice(&pixel_type.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&1i32.to_le_bytes());
        out.extend_from_slice(&1i32.to_le_bytes());
    }
    out.push(0);
    out
}

fn box2i(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for value in [0i32, 0, width as i32 - 1, height as i32 - 1] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

fn attribute(out: &mut Vec<u8>, name: &str, kind: &str, data: &[u8]) {
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    out.extend_from_slice(kind.as_bytes());
    out.push(0);
    out.extend_from_slice(&(data.len() as i32).to_le_bytes());
    out.extend_from_slice(data);
}
