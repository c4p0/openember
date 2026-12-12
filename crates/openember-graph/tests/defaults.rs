//! A file with missing fields loads and takes the defaults.

use openember_core::SimParams;
use openember_graph::document::Document;
use openember_graph::{RenderParams, ShapeKind};

/// No name, no links, no id counter, no solver parameters, no render fields.
const MINIMAL: &str = r#"{
  "version": 1,
  "graph": {
    "nodes": [
      { "id": 3, "type": "simulation" }
    ]
  }
}"#;

#[test]
fn a_missing_field_takes_its_default() {
    let document = Document::parse_json(MINIMAL).expect("a short file still loads");
    assert_eq!(document.graph.nodes().len(), 1);
    assert!(document.graph.links().is_empty());

    let node = &document.graph.nodes()[0];
    assert_eq!(node.id, openember_graph::NodeId(3));
    assert_eq!(node.name, "Simulation");

    let compiled = document.compile().expect("the default graph compiles");
    assert_eq!(compiled.params, SimParams::default());
    assert_eq!(compiled.resolution, 128);
    assert!(compiled.emitters.is_empty());
    assert_eq!(compiled.render, RenderParams::default());
    assert_eq!(compiled.render.exposure, 1.2);
    assert_eq!(ShapeKind::default(), ShapeKind::Sphere);
}

#[test]
fn an_empty_object_loads() {
    let document = Document::parse_json("{}").expect("an empty file loads");
    // An old file with no version is upgraded to the current one on load.
    assert_eq!(
        document.version,
        openember_graph::document::DOCUMENT_VERSION
    );
    assert!(document.graph.nodes().is_empty());
    assert!(
        document.compile().is_err(),
        "but it cannot run without a Simulation node"
    );
}

#[test]
fn the_id_counter_stays_ahead_of_loaded_nodes() {
    let mut document = Document::parse_json(MINIMAL).expect("the short file loads");
    let id = document
        .graph
        .add_node(openember_graph::NodeKind::Shape(Default::default()))
        .expect("add a shape");
    assert_eq!(id, openember_graph::NodeId(4));
}
