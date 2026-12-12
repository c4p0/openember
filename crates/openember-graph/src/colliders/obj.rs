//! A very small OBJ reader: vertices and triangles only.
//!
//! Materials, normals, texture coordinates and groups are ignored. A face with
//! more than three corners is fanned into triangles. The reader refuses a file
//! that is too big, too dense, or that holds no triangles at all.

use std::fs;
use std::path::Path;

use crate::GraphError;

/// Largest file the reader accepts, in bytes.
pub const MAX_BYTES: u64 = 256 * 1024;

/// Largest triangle count the reader accepts.
pub const MAX_TRIANGLES: usize = 20_000;

/// Reads an OBJ file into triangles, in metres as the file has them.
pub fn load_obj(path: &Path) -> Result<Vec<[[f32; 3]; 3]>, GraphError> {
    let name = path.display().to_string();
    let size = fs::metadata(path)
        .map_err(|error| GraphError::Mesh {
            path: name.clone(),
            reason: format!("cannot read the file: {error}"),
        })?
        .len();
    if size > MAX_BYTES {
        return Err(GraphError::Mesh {
            path: name,
            reason: format!("the file is {size} bytes; the limit is {MAX_BYTES}"),
        });
    }
    let text = fs::read_to_string(path).map_err(|error| GraphError::Mesh {
        path: name.clone(),
        reason: format!("cannot read the file as text: {error}"),
    })?;
    parse(&text, &name)
}

/// Parses OBJ text. `name` is only used in error messages.
pub fn parse(text: &str, name: &str) -> Result<Vec<[[f32; 3]; 3]>, GraphError> {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut triangles: Vec<[[f32; 3]; 3]> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let point = [
                    number_at(&mut parts, name, number, 0.0)?,
                    number_at(&mut parts, name, number, 0.0)?,
                    number_at(&mut parts, name, number, 0.0)?,
                ];
                vertices.push(point);
            }
            Some("f") => {
                let corners: Vec<usize> = parts
                    .map(|token| vertex_index(token, vertices.len(), name, number))
                    .collect::<Result<_, _>>()?;
                for corner in corners.windows(3) {
                    triangles.push([
                        vertices[corner[0]],
                        vertices[corner[1]],
                        vertices[corner[2]],
                    ]);
                    if triangles.len() > MAX_TRIANGLES {
                        return Err(GraphError::Mesh {
                            path: name.to_string(),
                            reason: format!("more than {MAX_TRIANGLES} triangles"),
                        });
                    }
                }
            }
            _ => {}
        }
    }
    if triangles.is_empty() {
        return Err(GraphError::Mesh {
            path: name.to_string(),
            reason: "the file has no triangles".to_string(),
        });
    }
    Ok(triangles)
}

/// One `x`, `y` or `z` value of a vertex line.
fn number_at<'a>(
    parts: &mut impl Iterator<Item = &'a str>,
    name: &str,
    line: usize,
    fallback: f32,
) -> Result<f32, GraphError> {
    match parts.next() {
        Some(text) => text.parse::<f32>().map_err(|_| GraphError::Mesh {
            path: name.to_string(),
            reason: format!("line {}: `{text}` is not a number", line + 1),
        }),
        None => Ok(fallback),
    }
}

/// Zero-based vertex index of one face corner.
///
/// `12`, `12/7` and `12//3` all mean vertex 12. A negative index counts back
/// from the last vertex, as the format allows.
fn vertex_index(
    token: &str,
    vertices: usize,
    name: &str,
    line: usize,
) -> Result<usize, GraphError> {
    let first = token.split('/').next().unwrap_or_default();
    let index: i64 = first.parse().map_err(|_| GraphError::Mesh {
        path: name.to_string(),
        reason: format!("line {}: `{token}` is not a face index", line + 1),
    })?;
    let index = if index < 0 {
        vertices as i64 + index
    } else {
        index - 1
    };
    if index < 0 || index as usize >= vertices {
        return Err(GraphError::Mesh {
            path: name.to_string(),
            reason: format!("line {}: face index {token} is out of range", line + 1),
        });
    }
    Ok(index as usize)
}
