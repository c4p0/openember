//! The versioned document, saved as one JSON file.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::camera::CameraParams;
use crate::timeline::Timeline;
use crate::{CompiledGraph, Graph, GraphError, compile, compile_with_root};

/// The document version this build writes.
pub const DOCUMENT_VERSION: u32 = 2;

/// Extension used by the app for a graph document.
pub const DOCUMENT_EXTENSION: &str = "oeg";

/// One node graph, plus its format version and a display name.
///
/// Every field has a default, so an older file that is missing a field still
/// loads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Document {
    /// Format version.
    pub version: u32,
    /// Name of the document, for example `plume`.
    pub name: String,
    /// The nodes and links.
    pub graph: Graph,
    /// Playback range and keyframes. Missing in older files.
    pub timeline: Timeline,
    /// One line about the effect, for the preset library.
    pub description: String,
    /// Search words, for the preset library.
    pub tags: Vec<String>,
    /// The saved camera. Missing in older files, then the default look.
    pub camera: CameraParams,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            version: DOCUMENT_VERSION,
            name: "untitled".to_string(),
            graph: Graph::default(),
            timeline: Timeline::default(),
            camera: CameraParams::default(),
            description: String::new(),
            tags: Vec::new(),
        }
    }
}

impl Document {
    /// A version 1 document around a graph.
    ///
    /// Nodes that came in without a canvas position get one, so a document made
    /// in code and the same document read back from disk compare equal.
    pub fn new(name: &str, graph: Graph) -> Self {
        let mut graph = graph;
        crate::layout::auto_layout(&mut graph);
        Self {
            version: DOCUMENT_VERSION,
            name: name.to_string(),
            graph,
            timeline: Timeline::default(),
            description: String::new(),
            tags: Vec::new(),
            camera: CameraParams::default(),
        }
    }

    /// Compiles the graph for the solver.
    pub fn compile(&self) -> Result<CompiledGraph, GraphError> {
        compile(&self.graph)
    }

    /// Compiles the graph, reading mesh files relative to `root`.
    pub fn compile_with_root(&self, root: &Path) -> Result<CompiledGraph, GraphError> {
        compile_with_root(&self.graph, Some(root))
    }

    /// Re-reads every Shape mesh and puts its problem on the node.
    ///
    /// The compile already reports a problem on the compiled copy; this copies
    /// it onto the document so the panel can show one plain line. A shape that
    /// cannot be read keeps its primitive and the scene still loads.
    pub fn sync_mesh_errors(&mut self, root: Option<&Path>) {
        let ids: Vec<crate::NodeId> = self
            .graph
            .nodes()
            .iter()
            .filter(|node| matches!(node.kind, crate::NodeKind::Shape(_)))
            .map(|node| node.id)
            .collect();
        for id in ids {
            let Some(node) = self.graph.node_mut(id) else {
                continue;
            };
            let crate::NodeKind::Shape(shape) = &mut node.kind else {
                continue;
            };
            shape.mesh_error = crate::compile::mesh_error_for(shape, root);
        }
    }

    /// Pretty JSON, with a final newline.
    pub fn to_json(&self) -> Result<String, GraphError> {
        let mut text = serde_json::to_string_pretty(self)?;
        text.push('\n');
        Ok(text)
    }

    /// Reads JSON. Missing fields take their defaults; a newer version fails.
    ///
    /// A file written before version 2 is upgraded here: the old `noise`,
    /// `point` and `directional` force kinds already read as `turbulence`,
    /// `vortex` and `wind` through serde aliases, and `attract: true` becomes
    /// a vortex pull of -1 when the force compiles. The version is set to the
    /// current one so the next save is a version 2 file.
    pub fn parse_json(text: &str) -> Result<Self, GraphError> {
        let mut document: Self = serde_json::from_str(text)?;
        if document.version > DOCUMENT_VERSION {
            return Err(GraphError::Version {
                found: document.version,
            });
        }
        document.version = DOCUMENT_VERSION;
        document.graph.reindex();
        document.graph.validate()?;
        Ok(document)
    }

    /// Writes the document to `path` and makes the parent folder.
    pub fn save(&self, path: &Path) -> Result<(), GraphError> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|source| GraphError::Write {
                path: path.display().to_string(),
                source,
            })?;
        }
        fs::write(path, self.to_json()?).map_err(|source| GraphError::Write {
            path: path.display().to_string(),
            source,
        })
    }

    /// Reads a document from `path`.
    pub fn load(path: &Path) -> Result<Self, GraphError> {
        let text = fs::read_to_string(path).map_err(|source| GraphError::Read {
            path: path.display().to_string(),
            source,
        })?;
        Self::parse_json(&text)
    }
}
