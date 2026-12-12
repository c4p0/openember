//! Forces: kinds, push vectors, masks and the mask chain.

use openember_graph::document::Document;
use openember_graph::{
    ChannelMask, ForceKind, ForceParams, Graph, NodeId, NodeKind, Pin, PinKind, PinRef,
};

fn force_out(id: NodeId) -> PinRef {
    PinRef::new(id, Pin::output(PinKind::Force))
}

fn force_in(id: NodeId) -> PinRef {
    PinRef::new(id, Pin::input(PinKind::Force))
}

/// A graph with one Simulation node, ready for forces.
fn graph_with_sim() -> (Graph, NodeId) {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("the first Simulation node fits");
    (graph, sim)
}

#[test]
fn every_kind_keeps_its_mask_bits() {
    let (mut graph, sim) = graph_with_sim();
    let cases = [
        (ForceKind::Noise, ChannelMask::all(), 31),
        (ForceKind::Wind, ChannelMask::velocity_only(), 28),
        (
            ForceKind::Vortex,
            ChannelMask {
                density: true,
                temperature: false,
                velocity: [false; 3],
            },
            1,
        ),
        (
            ForceKind::Point,
            ChannelMask {
                density: false,
                temperature: true,
                velocity: [true, false, false],
            },
            6,
        ),
        (ForceKind::Directional, ChannelMask::none(), 0),
    ];
    for (kind, mask, _) in cases {
        let id = graph
            .add_node(NodeKind::Force(ForceParams {
                kind,
                mask,
                ..ForceParams::default()
            }))
            .expect("a force always fits");
        graph
            .add_link(force_out(id), force_in(sim))
            .expect("a force feeds the Simulation node");
    }

    let compiled = Document::new("masks", graph)
        .compile()
        .expect("the graph compiles");
    assert_eq!(compiled.forces.len(), cases.len());
    for (force, (kind, mask, bits)) in compiled.forces.iter().zip(cases) {
        assert_eq!(force.kind, kind);
        assert_eq!(force.mask, mask);
        assert_eq!(force.mask.bits(), bits, "{}", kind.label());
    }
}

#[test]
fn a_rotation_turns_the_push_vector() {
    let (mut graph, sim) = graph_with_sim();
    let id = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Vortex,
            axis: [1.0, 0.0, 0.0],
            rotation: [0.0, 90.0, 0.0],
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    graph
        .add_link(force_out(id), force_in(sim))
        .expect("a force feeds the Simulation node");

    let compiled = Document::new("rotation", graph)
        .compile()
        .expect("the graph compiles");
    let axis = compiled.forces[0].axis;
    assert!(axis[0].abs() < 1.0e-5, "x is gone: {axis:?}");
    assert!(axis[1].abs() < 1.0e-5, "y is gone: {axis:?}");
    assert!((axis[2] + 1.0).abs() < 1.0e-5, "z is -1: {axis:?}");
}

#[test]
fn a_wind_uses_its_direction_and_a_vortex_its_axis() {
    let (mut graph, sim) = graph_with_sim();
    let wind = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Wind,
            direction: [0.0, 0.0, 2.0],
            axis: [0.0, 1.0, 0.0],
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    let vortex = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Vortex,
            direction: [0.0, 0.0, 2.0],
            axis: [0.0, 1.0, 0.0],
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    graph
        .add_link(force_out(wind), force_in(sim))
        .expect("a force feeds the Simulation node");
    graph
        .add_link(force_out(vortex), force_in(sim))
        .expect("a force feeds the Simulation node");

    let compiled = Document::new("vectors", graph)
        .compile()
        .expect("the graph compiles");
    assert_eq!(compiled.forces[0].axis, [0.0, 0.0, 1.0], "wind direction");
    assert_eq!(compiled.forces[1].axis, [0.0, 1.0, 0.0], "vortex axis");
}

#[test]
fn the_mask_chain_limits_the_second_force() {
    let (mut graph, sim) = graph_with_sim();
    let narrow = ChannelMask {
        density: false,
        temperature: false,
        velocity: [true, false, false],
    };
    let first = graph
        .add_node(NodeKind::Force(ForceParams {
            mask: narrow,
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    let second = graph
        .add_node(NodeKind::Force(ForceParams {
            mask: ChannelMask::all(),
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    let loose = graph
        .add_node(NodeKind::Force(ForceParams {
            mask: ChannelMask::all(),
            ..ForceParams::default()
        }))
        .expect("a force always fits");

    graph
        .add_link(force_out(first), force_in(second))
        .expect("a force chain is allowed");
    graph
        .add_link(force_out(second), force_in(sim))
        .expect("the chain feeds the Simulation node");
    graph
        .add_link(force_out(loose), force_in(sim))
        .expect("a force feeds the Simulation node");

    let compiled = Document::new("chain", graph)
        .compile()
        .expect("the graph compiles");
    assert_eq!(compiled.forces.len(), 2);
    assert_eq!(
        compiled.forces[0].mask, narrow,
        "the second force is limited by the first"
    );
    assert_eq!(compiled.forces[0].mask.bits(), 4);
    assert_eq!(
        compiled.forces[1].mask,
        ChannelMask::all(),
        "a force with nothing upstream keeps its own mask"
    );
}

#[test]
fn a_mask_with_no_channel_does_nothing() {
    let empty = ChannelMask::none();
    assert!(empty.is_empty());
    assert_eq!(empty.bits(), 0);
    assert_eq!(empty.label(), "none");
    assert_eq!(ChannelMask::all().label(), "all");
    assert_eq!(ChannelMask::all().bits(), 31);
    assert_eq!(
        ChannelMask {
            density: false,
            temperature: true,
            velocity: [false, true, false],
        }
        .label(),
        "temperature+velocity.y"
    );
    assert_eq!(ChannelMask::all().and(empty), empty);
}
