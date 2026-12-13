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
fn a_second_simulation_node_is_allowed() {
    let mut graph = Graph::default();
    let first = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("the first Simulation node fits");
    let second = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("a second solver solves its own box");
    assert_ne!(first, second);
    assert_eq!(graph.nodes().len(), 2);
    graph.validate().expect("two solvers are a valid graph");
}

#[test]
fn a_blend_takes_a_volume_and_a_second_solver() {
    let mut graph = Graph::default();
    let first = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("a solver");
    let second = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("a second solver");
    let blend = graph
        .add_node(NodeKind::Blend(Default::default()))
        .expect("a blend");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("a render");
    // The first volume comes down the volume chain, through a Blur.
    let blur = graph
        .add_node(NodeKind::Blur(Default::default()))
        .expect("a blur");
    graph
        .add_link(
            openember_graph::PinRef {
                node: first,
                pin: openember_graph::Pin::output(openember_graph::PinKind::Simulation),
            },
            openember_graph::PinRef {
                node: blur,
                pin: openember_graph::Pin::input(openember_graph::PinKind::Simulation),
            },
        )
        .expect("the first solver feeds the blur");
    graph
        .add_link(
            openember_graph::PinRef {
                node: blur,
                pin: openember_graph::Pin::output(openember_graph::PinKind::Volume),
            },
            openember_graph::PinRef {
                node: blend,
                pin: openember_graph::Pin::input(openember_graph::PinKind::Volume),
            },
        )
        .expect("the first volume goes in");
    graph
        .add_link(
            openember_graph::PinRef {
                node: second,
                pin: openember_graph::Pin::output(openember_graph::PinKind::Simulation),
            },
            openember_graph::PinRef {
                node: blend,
                pin: openember_graph::Pin::input(openember_graph::PinKind::Simulation),
            },
        )
        .expect("the second solver goes in");
    graph
        .add_link(
            openember_graph::PinRef {
                node: blend,
                pin: openember_graph::Pin::output(openember_graph::PinKind::Volume),
            },
            openember_graph::PinRef {
                node: render,
                pin: openember_graph::Pin::input(openember_graph::PinKind::Volume),
            },
        )
        .expect("the blend feeds the render");
    graph.validate().expect("the blend graph is valid");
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
