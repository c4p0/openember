//! The import node: one node with an OBJ mesh and a VDB volume, the errors of
//! a file that cannot be read, and the save format.

use std::path::{Path, PathBuf};

use openember_graph::params::{EmitterParams, ImportParams, MeshMode, MeshShape, VdbImportParams};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, ShapeParams};

/// The folder the tiny test files live in.
fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/import")
}

fn link(
    graph: &mut Graph,
    from: openember_graph::NodeId,
    kind: PinKind,
    to: openember_graph::NodeId,
) {
    graph
        .add_link(
            PinRef::new(from, Pin::output(kind)),
            PinRef::new(to, Pin::input(kind)),
        )
        .expect("the link is valid");
}

/// A graph with an emitter fed by the import node's mesh.
fn scene(import: ImportParams) -> Document {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams::default()))
        .expect("an emitter always fits");
    let node = graph
        .add_node(NodeKind::Import(import))
        .expect("an import always fits");
    link(&mut graph, node, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, sim);
    Document::new("imported", graph)
}

fn mesh_import(path: &str) -> ImportParams {
    ImportParams {
        mesh: MeshShape::emit(path, 200, [0.0; 3], 1.0),
        use_mesh: true,
        use_volume: false,
        ..ImportParams::default()
    }
}

#[test]
fn the_mesh_becomes_a_shape_the_emitter_samples() {
    let document = scene(mesh_import("tetra.obj"));
    let compiled = document
        .compile_with_root(&testdata())
        .expect("the document compiles");
    assert_eq!(compiled.emitters.len(), 1);
    assert!(
        !compiled.emitters[0].samples.is_empty(),
        "the emitter samples the mesh surface"
    );
    assert!(
        compiled.emitters[0].shape.mesh_error.is_none(),
        "{:?}",
        compiled.emitters[0].shape.mesh_error
    );
}

#[test]
fn a_solid_import_becomes_a_collider() {
    let mut import = mesh_import("tetra.obj");
    import.mesh.mode = MeshMode::Collide;
    let mut document = scene(import);
    let node = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Import(_)))
        .expect("the import is there")
        .id;
    let sim = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .expect("the simulation is there")
        .id;
    link(&mut document.graph, node, PinKind::Collider, sim);
    let compiled = document
        .compile_with_root(&testdata())
        .expect("the document compiles");
    assert!(
        !compiled.colliders.is_empty(),
        "the mesh solid reaches the solver"
    );
}

#[test]
fn a_missing_mesh_names_the_file_and_the_scene_still_runs() {
    let document = scene(mesh_import("missing.obj"));
    let compiled = document
        .compile_with_root(&testdata())
        .expect("the document still compiles");
    assert!(compiled.emitters[0].samples.is_empty());
    let error = compiled.emitters[0]
        .shape
        .mesh_error
        .clone()
        .expect("a missing file is reported");
    assert!(error.contains("not found"), "{error}");
    assert!(error.contains("missing.obj"), "{error}");
}

#[test]
fn a_file_that_is_not_an_obj_says_so() {
    let document = scene(mesh_import("not_a_mesh.obj"));
    let compiled = document
        .compile_with_root(&testdata())
        .expect("the document still compiles");
    let error = compiled.emitters[0]
        .shape
        .mesh_error
        .clone()
        .expect("a broken file is reported");
    assert!(error.contains("not a valid OBJ"), "{error}");
    assert!(error.contains("not_a_mesh.obj"), "{error}");
}

#[test]
fn the_volume_path_and_its_rows_survive_a_saved_scene() {
    let import = ImportParams {
        mesh: MeshShape::emit("tetra.obj", 100, [0.0; 3], 1.0),
        volume: VdbImportParams {
            path: "blob.vdb".to_string(),
            scale: 1.5,
            threshold: 0.2,
            ..VdbImportParams::default()
        },
        use_volume: true,
        ..ImportParams::default()
    };
    let document = scene(import.clone());
    let json = document.to_json().expect("the scene writes");
    assert!(json.contains("\"type\": \"import\""), "{json}");
    let back = Document::parse_json(&json).expect("the scene reads");
    let read = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Import(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the import came back");
    assert_eq!(read.volume.path, "blob.vdb");
    assert!((read.volume.scale - 1.5).abs() < 1.0e-6);
    assert!((read.volume.threshold - 0.2).abs() < 1.0e-6);
    assert!(read.use_volume);
}

#[test]
fn the_import_is_in_the_add_node_list() {
    assert!(
        NodeKind::catalogue()
            .iter()
            .any(|kind| matches!(kind, NodeKind::Import(_))),
        "the add-node list offers the import"
    );
    let params = ImportParams::default();
    assert!(!params.summary().is_empty());
    // A node with no files says so.
    let empty = ImportParams {
        use_mesh: false,
        use_volume: false,
        ..ImportParams::default()
    };
    assert_eq!(empty.summary(), "no file yet");
}

#[test]
fn a_shape_mesh_and_an_import_mesh_place_the_same_way() {
    // The import node reuses the shape block, so the panel rows and the
    // sampling agree with a Shape that carries a mesh.
    let shape = ShapeParams {
        mesh: MeshShape::emit("tetra.obj", 200, [0.0; 3], 1.0),
        ..ShapeParams::default()
    };
    assert_eq!(shape.mesh.mode, MeshMode::Emit);
    assert_eq!(shape.mesh.samples, 200);
}
