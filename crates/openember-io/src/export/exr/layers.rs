//! A multi-layer EXR: one layer per render pass, in one file.
//!
//! Each layer is a group of four float channels named `<layer>.R`, `<layer>.G`,
//! `<layer>.B` and `<layer>.A`, which is how OpenEXR, Nuke and Blender group
//! channels into layers. The file is one part, scanline, with no compression,
//! so a value goes to disk as it was.

use std::path::Path;

use super::super::frames::ExportFailure;
use crate::ExportError;

/// Magic of an OpenEXR file.
const MAGIC: u32 = 0x0131_2f76;
/// Version 2, one part, scanline image.
const VERSION: u32 = 2;
/// Pixel type of a 32-bit float channel.
const PIXEL_FLOAT: i32 = 2;
/// No compression.
const NO_COMPRESSION: u8 = 0;

/// One layer: its name and its RGBA floats, row-major.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// Layer name, for example `beauty`.
    pub name: String,
    /// RGBA floats, `width * height * 4` of them.
    pub rgba: Vec<f32>,
}

impl Layer {
    /// A layer with a zeroed buffer of the given size.
    pub fn new(name: &str, width: u32, height: u32) -> Self {
        Self {
            name: name.to_string(),
            rgba: vec![0.0; width as usize * height as usize * 4],
        }
    }
}

/// The channel suffixes of one layer, in the order the format asks for.
const SUFFIXES: [(&str, usize); 4] = [("A", 3), ("B", 2), ("G", 1), ("R", 0)];

/// Writes every layer into one EXR file.
pub fn write_exr_layers(
    path: &Path,
    width: u32,
    height: u32,
    layers: &[Layer],
) -> Result<(), ExportFailure> {
    if width == 0 || height == 0 {
        return Err(ExportFailure::Settings(
            "the image size has a zero side".into(),
        ));
    }
    if layers.is_empty() {
        return Err(ExportFailure::Settings("no layers to write".into()));
    }
    let expected = width as usize * height as usize * 4;
    for layer in layers {
        if layer.rgba.len() != expected {
            return Err(ExportError::ImageSize {
                expected,
                found: layer.rgba.len(),
            }
            .into());
        }
    }
    let bytes = encode(width, height, layers)?;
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

/// One channel of the file: its full name and where its values come from.
struct Channel<'a> {
    name: String,
    layer: &'a Layer,
    slot: usize,
}

/// Builds the file in memory.
pub fn encode(width: u32, height: u32, layers: &[Layer]) -> Result<Vec<u8>, ExportFailure> {
    let mut channels: Vec<Channel<'_>> = Vec::with_capacity(layers.len() * 4);
    for layer in layers {
        for (suffix, slot) in SUFFIXES {
            channels.push(Channel {
                name: format!("{}.{suffix}", layer.name),
                layer,
                slot,
            });
        }
    }
    // The format asks for channels in alphabetical order.
    channels.sort_by(|left, right| left.name.cmp(&right.name));

    let header = header(width, height, &channels);
    let scanline_bytes = width as usize * channels.len() * 4;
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
        for channel in &channels {
            for x in 0..width as usize {
                let value = channel.layer.rgba[(y * width as usize + x) * 4 + channel.slot];
                out.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// The header: attributes, then the empty name that ends the list.
fn header(width: u32, height: u32, channels: &[Channel<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    attribute(&mut out, "channels", "chlist", &channel_list(channels));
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

fn channel_list(channels: &[Channel<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    for channel in channels {
        out.extend_from_slice(channel.name.as_bytes());
        out.push(0);
        out.extend_from_slice(&PIXEL_FLOAT.to_le_bytes());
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

/// Reads a multi-layer file back: the size and every layer, in file order.
pub fn read_exr_layers(path: &Path) -> Result<(u32, u32, Vec<Layer>), ExportFailure> {
    let bytes = std::fs::read(path).map_err(|source| ExportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    decode(&bytes)
}

/// Parses a multi-layer file in memory.
pub fn decode(bytes: &[u8]) -> Result<(u32, u32, Vec<Layer>), ExportFailure> {
    let bad = |text: &str| ExportFailure::Frames(format!("EXR: {text}"));
    if bytes.len() < 8 || u32::from_le_bytes(bytes[0..4].try_into().unwrap()) != MAGIC {
        return Err(bad("not an OpenEXR file"));
    }
    let mut cursor = 8usize;
    let mut window = None;
    let mut names: Vec<String> = Vec::new();
    loop {
        let Some((name, next)) = read_cstring(bytes, cursor) else {
            return Err(bad("truncated header"));
        };
        cursor = next;
        if name.is_empty() {
            break;
        }
        let Some((_kind, next)) = read_cstring(bytes, cursor) else {
            return Err(bad("truncated attribute type"));
        };
        cursor = next;
        let size = read_i32(bytes, &mut cursor).ok_or_else(|| bad("truncated size"))? as usize;
        let data = bytes
            .get(cursor..cursor + size)
            .ok_or_else(|| bad("truncated attribute"))?;
        cursor += size;
        match name.as_str() {
            "dataWindow" => {
                let values: Vec<i32> = data
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|chunk| i32::from_le_bytes(*chunk))
                    .collect();
                if values.len() == 4 {
                    window = Some((
                        (values[2] - values[0] + 1) as u32,
                        (values[3] - values[1] + 1) as u32,
                    ));
                }
            }
            "channels" => names = parse_channels(data),
            _ => {}
        }
    }
    let (width, height) = window.ok_or_else(|| bad("no dataWindow"))?;
    // Group the channels by the part before the last dot.
    let mut layers: Vec<Layer> = Vec::new();
    let mut slots: Vec<(usize, usize)> = Vec::new();
    for name in &names {
        let (layer_name, suffix) = match name.rsplit_once('.') {
            Some((layer, suffix)) => (layer.to_string(), suffix.to_string()),
            None => return Err(bad(&format!("channel {name} has no layer"))),
        };
        let slot = match suffix.as_str() {
            "R" => 0,
            "G" => 1,
            "B" => 2,
            "A" => 3,
            other => return Err(bad(&format!("unknown channel suffix {other}"))),
        };
        let index = match layers.iter().position(|layer| layer.name == layer_name) {
            Some(index) => index,
            None => {
                layers.push(Layer::new(&layer_name, width, height));
                layers.len() - 1
            }
        };
        slots.push((index, slot));
    }
    let plane = width as usize * height as usize * 4;
    let mut flat = vec![0.0f32; layers.len() * plane];
    for y in 0..height as usize {
        let offset =
            read_u64(bytes, cursor + y * 8).ok_or_else(|| bad("truncated table"))? as usize;
        let mut at = offset + 4;
        for &(index, slot) in &slots {
            for x in 0..width as usize {
                let value = read_f32(bytes, at).ok_or_else(|| bad("truncated scanline"))?;
                flat[index * plane + (y * width as usize + x) * 4 + slot] = value;
                at += 4;
            }
        }
    }
    for (index, layer) in layers.iter_mut().enumerate() {
        layer
            .rgba
            .copy_from_slice(&flat[index * plane..(index + 1) * plane]);
    }
    Ok((width, height, layers))
}

fn parse_channels(data: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = 0usize;
    while let Some((name, next)) = read_cstring(data, at) {
        if name.is_empty() {
            break;
        }
        names.push(name);
        at = next + 16;
    }
    names
}

fn read_cstring(bytes: &[u8], from: usize) -> Option<(String, usize)> {
    let rest = bytes.get(from..)?;
    let end = rest.iter().position(|&byte| byte == 0)?;
    Some((
        String::from_utf8_lossy(&rest[..end]).into_owned(),
        from + end + 1,
    ))
}

fn read_i32(bytes: &[u8], cursor: &mut usize) -> Option<i32> {
    let value = i32::from_le_bytes(bytes.get(*cursor..*cursor + 4)?.try_into().ok()?);
    *cursor += 4;
    Some(value)
}

fn read_u64(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

fn read_f32(bytes: &[u8], at: usize) -> Option<f32> {
    Some(f32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
