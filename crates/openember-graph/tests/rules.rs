//! The link rules: one Simulation node, one link per output, no cycles.

use openember_graph::params::ForceParams;
use openember_graph::{Graph, GraphError, NodeId, NodeKind, Pin, PinKind, PinRef};

fn force_out(id: NodeId) -> PinRef {
    PinRef::new(id, Pin::output(PinKind::Force))
}

fn force_in(id: NodeId) -> PinRef {
    PinRef::new(id, Pin::input(PinKind::Force))
}

#[test]
fn a_cycle_is_rejected() {
    let mut graph = Graph::default();
    let first = graph
        .add_node(NodeKind::Force(ForceParams::default()))
        .expect("add the first force");
    let second = graph
        .add_node(NodeKind::Force(ForceParams::default()))
        .expect("add the second force");

    graph
        .add_link(force_out(first), force_in(second))
        .expect("a chain is allowed");

    let error = graph
        .add_link(force_out(second), force_in(first))
        .expect_err("the loop must be refused");
    assert!(matches!(error, GraphError::Cycle { .. }), "got {error}");
    assert_eq!(graph.links().len(), 1, "the refused link is not stored");
}

#[test]
fn a_second_simulation_node_is_rejected() {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("the first Simulation node fits");
    let error = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect_err("the second Simulation node must be refused");
    assert!(
        matches!(error, GraphError::DuplicateSimulation),
        "got {error}"
    );
    assert_eq!(graph.nodes().len(), 1);
}

#[test]
fn an_output_pin_takes_one_link() {
    let mut graph = Graph::default();
    let shape = graph
        .add_node(NodeKind::Shape(Default::default()))
        .expect("add a shape");
    let first = graph
        .add_node(NodeKind::Emitter(Default::default()))
        .expect("add the first emitter");
    let second = graph
        .add_node(NodeKind::Emitter(Default::default()))
        .expect("add the second emitter");

    let out = PinRef::new(shape, Pin::output(PinKind::Shape));
    graph
        .add_link(out, PinRef::new(first, Pin::input(PinKind::Shape)))
        .expect("the first link fits");
    let error = graph
        .add_link(out, PinRef::new(second, Pin::input(PinKind::Shape)))
        .expect_err("the output is already used");
    assert!(matches!(error, GraphError::OutputInUse(_)), "got {error}");
}

#[test]
fn pins_must_match_their_type() {
    let mut graph = Graph::default();
    let shape = graph
        .add_node(NodeKind::Shape(Default::default()))
        .expect("add a shape");
    let simulation = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("add a simulation");

    let error = graph
        .add_link(
            PinRef::new(shape, Pin::output(PinKind::Shape)),
            PinRef::new(simulation, Pin::input(PinKind::Emitter)),
        )
        .expect_err("a shape does not feed an emitter pin");
    assert!(
        matches!(error, GraphError::TypeMismatch { .. }),
        "got {error}"
    );

    let error = graph
        .add_link(
            PinRef::new(shape, Pin::input(PinKind::Shape)),
            PinRef::new(simulation, Pin::input(PinKind::Emitter)),
        )
        .expect_err("a link starts at an output");
    assert!(matches!(error, GraphError::NotOutput(_)), "got {error}");
}
