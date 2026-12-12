//! The OBJ reader, kept here as the graph's entry point.
//!
//! The parser itself lives in `openember-mesh`; this module maps its errors
//! into [`crate::GraphError::Mesh`] so callers keep one error type.

use std::path::Path;

pub use openember_mesh::{MAX_BYTES, MAX_TRIANGLES};

use crate::GraphError;

/// Reads an OBJ file into triangles, in metres as the file has them.
pub fn load_obj(path: &Path) -> Result<Vec<[[f32; 3]; 3]>, GraphError> {
    openember_mesh::load(path).map_err(mesh_error)
}

/// Parses OBJ text. `name` is only used in error messages.
pub fn parse(text: &str, name: &str) -> Result<Vec<[[f32; 3]; 3]>, GraphError> {
    openember_mesh::parse_named(text, name).map_err(mesh_error)
}

fn mesh_error(error: openember_mesh::MeshError) -> GraphError {
    GraphError::Mesh {
        path: error.path,
        reason: error.reason,
    }
}
