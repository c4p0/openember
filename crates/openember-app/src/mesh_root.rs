//! Where the app looks for a mesh file.
//!
//! A relative mesh path is joined to the document's folder when the scene came
//! from a file, and to the repository root otherwise, so a built-in preset
//! finds `assets/meshes/...` whatever folder the process was started in.

use std::path::{Path, PathBuf};

use openember_graph::{CompiledGraph, Document};

/// The repository root this binary was built in.
pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The folder a relative mesh path is joined to.
pub(crate) fn root_for(document: Option<&Path>) -> PathBuf {
    match document.and_then(|path| path.parent()) {
        Some(folder) => folder.to_path_buf(),
        None => repo_root(),
    }
}

/// Compiles `document` with meshes read from the right folder, then copies any
/// mesh problem onto the document so the panel can show one plain line.
pub(crate) fn compile(
    document: &mut Document,
    document_path: Option<&Path>,
) -> Result<CompiledGraph, String> {
    let root = root_for(document_path);
    let compiled = document
        .compile_with_root(&root)
        .map_err(|error| error.to_string())?;
    document.sync_mesh_errors(Some(&root));
    crate::import_files::load_all(document, &root);
    Ok(compiled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_file_uses_its_own_folder() {
        assert_eq!(
            root_for(Some(Path::new("/tmp/scenes/cup.oeg"))),
            PathBuf::from("/tmp/scenes")
        );
    }

    #[test]
    fn a_built_in_preset_uses_the_repo_root() {
        let root = root_for(None);
        assert!(
            root.join("assets/meshes/funnel.obj").is_file(),
            "repo root is {}",
            root.display()
        );
    }

    #[test]
    fn a_preset_compiles_its_mesh_from_any_working_folder() {
        let mut document = openember_graph::presets::graph_preset("funnel_flame").expect("preset");
        let compiled = compile(&mut document, None).expect("compiles");
        let emitter = compiled
            .emitters
            .iter()
            .find(|emitter| !emitter.samples.is_empty())
            .expect("a mesh emitter");
        assert!(
            emitter.shape.mesh_error.is_none(),
            "{:?}",
            emitter.shape.mesh_error
        );
        let shape = document
            .graph
            .nodes()
            .iter()
            .find_map(|node| match &node.kind {
                openember_graph::NodeKind::Shape(shape) => Some(shape.clone()),
                _ => None,
            })
            .expect("a shape");
        assert!(shape.mesh_error.is_none());
    }
}
