//! Where the library looks for a mesh file.
//!
//! A relative mesh path is joined to the scene file's folder when the document
//! came from a file, and to the repository root otherwise, so a catalogue
//! preset finds `assets/meshes/...` whatever folder the process was started
//! in. This is the same rule the app uses.

use std::path::{Path, PathBuf};

use openember_graph::{CompiledGraph, Document};

/// The repository root this crate was built in.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The folder a relative mesh path is joined to.
pub fn root_for(scene: Option<&Path>) -> PathBuf {
    match scene.and_then(|path| path.parent()) {
        Some(folder) => folder.to_path_buf(),
        None => repo_root(),
    }
}

/// Compiles a document with its meshes read from `root`.
///
/// Any mesh problem is copied onto the document, so a panel can show one plain
/// line.
pub fn compile(document: &mut Document, root: &Path) -> Result<CompiledGraph, String> {
    let compiled = document
        .compile_with_root(root)
        .map_err(|error| error.to_string())?;
    document.sync_mesh_errors(Some(root));
    Ok(compiled)
}

/// Compiles a catalogue preset with its meshes read from `root`.
///
/// The root is a parameter rather than a constant so a test can pass the
/// repository root while the process runs from another folder.
pub fn compile_preset(name: &str, root: &Path) -> Result<CompiledGraph, String> {
    let mut document = openember_graph::presets::graph_preset(name)
        .ok_or_else(|| format!("unknown preset: {name}"))?;
    compile(&mut document, root)
}
