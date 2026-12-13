//! Each Simulation node compiles its own forces and colliders, and a scene with
//! one solver still saves and loads byte for byte.

use openember_graph::presets;
use openember_graph::{Document, NodeKind, compile, compile_for};

/// Every Simulation node of a graph, in node order.
fn simulations(document: &Document) -> Vec<openember_graph::NodeId> {
    document
        .graph
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Simulation(_)))
        .map(|node| node.id)
        .collect()
}

/// The force names wired to a Simulation node.
fn force_names(document: &Document, sim: openember_graph::NodeId) -> Vec<String> {
    let compiled = compile_for(&document.graph, sim, None).expect("the node compiles");
    compiled
        .forces
        .into_iter()
        .map(|force| force.name)
        .collect()
}

#[test]
fn the_wind_belongs_to_the_second_solver_only() {
    let document = presets::twin_wind_document();
    let sims = simulations(&document);
    assert_eq!(sims.len(), 2, "the preset has two solvers");
    assert!(
        force_names(&document, sims[0]).is_empty(),
        "the first solver has no force"
    );
    assert_eq!(force_names(&document, sims[1]), vec!["Wind".to_string()]);
}

#[test]
fn the_box_belongs_to_the_second_solver_only() {
    let document = presets::twin_colliders_document();
    let sims = simulations(&document);
    let first = compile_for(&document.graph, sims[0], None).expect("first");
    let second = compile_for(&document.graph, sims[1], None).expect("second");
    assert!(
        first.colliders.is_empty(),
        "the first solver has no collider"
    );
    assert_eq!(second.colliders.len(), 1, "the second solver has the box");
}

#[test]
fn a_force_wired_to_neither_solver_reaches_neither() {
    let mut document = presets::twin_wind_document();
    // A force node that nothing links to.
    document
        .graph
        .add_node(NodeKind::Force(Default::default()))
        .expect("a force always fits");
    let sims = simulations(&document);
    for sim in sims {
        let names = force_names(&document, sim);
        assert!(
            names.len() <= 1,
            "an unwired force reached a solver: {names:?}"
        );
        assert!(
            names.iter().all(|name| name == "Wind"),
            "an unwired force reached a solver: {names:?}"
        );
    }
}

#[test]
fn the_first_solver_keeps_its_compiled_physics() {
    // A one-solver scene: the whole-graph compile and the per-node compile
    // agree on every list, so the first solver solves as it always has.
    let document = presets::graph_preset("box_jet").expect("a known preset");
    let sim = simulations(&document)[0];
    let whole = compile(&document.graph).expect("the graph compiles");
    let mine = compile_for(&document.graph, sim, None).expect("the node compiles");
    assert_eq!(whole.emitters, mine.emitters);
    assert_eq!(whole.forces, mine.forces);
    assert_eq!(whole.masks, mine.masks);
}

#[test]
fn a_one_solver_scene_saves_and_loads_byte_for_byte() {
    let document = presets::graph_preset("box_jet").expect("a known preset");
    let first = document.to_json().expect("saves");
    // Read it back the way the app does, then save it again.
    let read: Document = serde_json::from_str(&first).expect("loads");
    let second = read.to_json().expect("saves again");
    assert_eq!(first, second, "a round trip changed the scene");
}
