//! The edits a canvas makes: links, deletes, positions and the auto layout.

use openember_graph::layout::{COLUMN, ROW, layout_all};
use openember_graph::{
    Document, Graph, GraphError, NodeId, NodeKind, Pin, PinKind, PinRef, presets,
};

fn pin(node: NodeId, kind: PinKind, input: bool) -> PinRef {
    PinRef::new(
        node,
        if input {
            Pin::input(kind)
        } else {
            Pin::output(kind)
        },
    )
}

#[test]
fn a_link_is_refused_when_the_types_differ() {
    let mut graph = presets::plume_document().graph;
    let simulation = graph.simulation().expect("simulation node").id;
    let shape = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Shape(_)))
        .expect("shape node")
        .id;
    let error = graph
        .add_link(
            pin(shape, PinKind::Shape, false),
            pin(simulation, PinKind::Mask, true),
        )
        .expect_err("a shape cannot feed a mask input");
    assert!(
        matches!(error, GraphError::TypeMismatch { .. }),
        "{error:?}"
    );
}

#[test]
fn a_link_is_refused_when_it_would_close_a_cycle() {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("simulation");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("render");
    graph
        .add_link(
            pin(simulation, PinKind::Simulation, false),
            pin(render, PinKind::Simulation, true),
        )
        .expect("simulation to render");
    let error = graph
        .add_link(
            pin(render, PinKind::Simulation, false),
            pin(simulation, PinKind::Simulation, true),
        )
        .expect_err("render has no output, and the link would loop");
    assert!(
        matches!(
            error,
            GraphError::MissingPin { .. } | GraphError::Cycle { .. }
        ),
        "{error:?}"
    );
    assert!(graph.would_cycle(render, simulation), "the loop is seen");
    assert!(!graph.would_cycle(simulation, render), "forward is fine");
}

#[test]
fn removing_a_node_removes_its_links() {
    let mut graph = presets::plume_document().graph;
    let links_before = graph.links().len();
    assert!(links_before > 0, "the plume has links");
    let emitter = graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Emitter(_)))
        .expect("emitter")
        .id;
    assert!(graph.remove_node(emitter));
    assert!(
        graph
            .links()
            .iter()
            .all(|link| link.from.node != emitter && link.to.node != emitter)
    );
    assert!(graph.links().len() < links_before);
}

#[test]
fn a_saved_graph_keeps_positions_and_links() {
    let mut graph = presets::plume_document().graph;
    let mut ids: Vec<NodeId> = graph.nodes().iter().map(|node| node.id).collect();
    ids.sort();
    graph.set_position(ids[0], [12.0, 34.0]);
    graph.set_position(ids[1], [-5.5, 0.0]);
    let document = Document::new("shapes", graph.clone());
    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(back.graph.links(), graph.links());
    assert_eq!(
        back.graph.node(ids[0]).unwrap().position,
        Some([12.0, 34.0])
    );
    assert_eq!(back.graph.node(ids[1]).unwrap().position, Some([-5.5, 0.0]));
}

#[test]
fn an_old_file_without_positions_gets_a_layout() {
    let graph = presets::plume_document().graph;
    let mut document = Document::new("old", graph);
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    // Strip every position, as a file from before this piece would be.
    for node in json["graph"]["nodes"].as_array_mut().expect("nodes") {
        node.as_object_mut().expect("object").remove("canvas");
    }
    document = Document::parse_json(&json.to_string()).expect("parse");
    let nodes = document.graph.nodes();
    assert!(!nodes.is_empty());
    for node in nodes {
        let position = node
            .position
            .unwrap_or_else(|| panic!("{} has no place", node.id));
        assert!(position[0] >= 0.0, "column {}", position[0]);
        assert!(position[1] >= 0.0, "row {}", position[1]);
        assert!(position[0] <= COLUMN * 15.5, "far column {}", position[0]);
        assert!(position[1] <= ROW * 15.5, "far row {}", position[1]);
    }
    // Two nodes never share a place.
    let mut places: Vec<[f32; 2]> = nodes.iter().filter_map(|node| node.position).collect();
    let before = places.len();
    places.sort_by(|a, b| a.partial_cmp(b).expect("ordered"));
    places.dedup();
    assert_eq!(places.len(), before, "two nodes share a place");
}

#[test]
fn the_layout_can_be_reset() {
    let mut graph = presets::plume_document().graph;
    let first = graph.nodes()[0].id;
    graph.set_position(first, [999.0, 999.0]);
    layout_all(&mut graph);
    assert_ne!(graph.node(first).unwrap().position, Some([999.0, 999.0]));
}
