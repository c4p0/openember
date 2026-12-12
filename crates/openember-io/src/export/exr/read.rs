//! Reading an EXR file back, so a test can prove the writer is correct.

use std::path::Path;

use super::super::frames::ExportFailure;
use crate::ExportError;

/// Magic of an OpenEXR file, shared with the writer.
const MAGIC: u32 = 0x0131_2f76;

/// Reads an EXR file written by [`write_exr_rgba`] back into RGBA floats.
pub fn read_exr_rgba(path: &Path) -> Result<(u32, u32, Vec<f32>), ExportFailure> {
    let bytes = std::fs::read(path).map_err(|source| ExportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    decode(&bytes)
}

/// Parses an EXR file in memory.
pub fn decode(bytes: &[u8]) -> Result<(u32, u32, Vec<f32>), ExportFailure> {
    let bad = |text: &str| ExportFailure::Frames(format!("EXR: {text}"));
    if bytes.len() < 8 || u32::from_le_bytes(bytes[0..4].try_into().unwrap()) != MAGIC {
        return Err(bad("not an OpenEXR file"));
    }
    let mut cursor = 8usize;
    let mut window = None;
    let mut channels: Vec<String> = Vec::new();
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
            "channels" => channels = parse_channels(data),
            _ => {}
        }
    }
    let (width, height) = window.ok_or_else(|| bad("no dataWindow"))?;
    let slots: Vec<usize> = channels
        .iter()
        .map(|name| match name.as_str() {
            "R" => 0,
            "G" => 1,
            "B" => 2,
            "A" => 3,
            _ => 3,
        })
        .collect();
    let mut out = vec![0.0f32; width as usize * height as usize * 4];
    for y in 0..height as usize {
        let offset =
            read_u64(bytes, cursor + y * 8).ok_or_else(|| bad("truncated table"))? as usize;
        let mut at = offset + 4;
        for (channel, slot) in slots.iter().enumerate() {
            let _ = channel;
            for x in 0..width as usize {
                let value = read_f32(bytes, at).ok_or_else(|| bad("truncated scanline"))?;
                out[(y * width as usize + x) * 4 + slot] = value;
                at += 4;
            }
        }
    }
    Ok((width, height, out))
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
