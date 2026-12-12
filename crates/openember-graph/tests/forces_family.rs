//! The Forces family: the new kinds, their falloff, and the Shape and Mask
//! inputs that cut a force to its own region.

use openember_graph::params::{
    ForceFalloff, ForceKind, ForceParams, ShapeKind, ShapeParams, VolumeMaskParams,
};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef};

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

/// A graph with one Simulation and one Force node of `params`.
fn scene(params: ForceParams) -> (Document, openember_graph::NodeId) {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let force = graph.add_node(NodeKind::Force(params)).expect("a force");
    link(&mut graph, force, PinKind::Force, sim);
    (Document::new("forces", graph), force)
}

fn new_kinds() -> [ForceKind; 5] {
    [
        ForceKind::Line,
        ForceKind::Toroidal,
        ForceKind::Point,
        ForceKind::VectorField,
        ForceKind::Vorticles,
    ]
}

#[test]
fn every_new_kind_round_trips_through_a_scene() {
    for kind in new_kinds() {
        let params = ForceParams {
            kind,
            strength: 2.5,
            length: 0.8,
            swirl: 0.7,
            radius: 0.4,
            pull: -0.3,
            falloff_mode: ForceFalloff::InverseSquare,
            vorticles: 9,
            vorticle_size: 0.12,
            spin: -0.6,
            seed: 21,
            ..ForceParams::default()
        };
        let (document, force) = scene(params);
        let json = document.to_json().expect("the scene writes");
        let back = Document::parse_json(&json).expect("the scene reads");
        let node = back.graph.node(force).expect("the node is back");
        let NodeKind::Force(read) = &node.kind else {
            panic!("the node came back as another kind");
        };
        assert_eq!(read, &params, "{} did not round trip", kind.label());
    }
}

#[test]
fn a_shape_cuts_a_force_to_its_own_region() {
    let (mut document, force) = scene(ForceParams::default());
    let shape = document
        .graph
        .add_node(NodeKind::Shape(ShapeParams {
            kind: openember_graph::params::ShapeKind::Box,
            size: [0.5, 0.5, 0.5],
            position: [0.0, 0.4, 0.0],
            ..ShapeParams::default()
        }))
        .expect("a shape");
    link(&mut document.graph, shape, PinKind::Shape, force);
    let compiled = document.compile().expect("the document compiles");
    let region = compiled.forces[0].region;
    assert_eq!(region.kind, 1, "a shape gives a box region");
    assert!(
        (region.centre[1] - 0.4).abs() < 1.0e-4,
        "centred on the shape"
    );
    assert!(
        (region.size[0] - 0.5).abs() < 1.0e-3,
        "the box spans the shape, got {:?}",
        region.size
    );
}

#[test]
fn a_mask_cuts_a_force_to_a_sphere() {
    let (mut document, force) = scene(ForceParams::default());
    let mask = document
        .graph
        .add_node(NodeKind::VolumeMask(VolumeMaskParams {
            shape: ShapeParams::sphere(0.3, [0.0, 0.0, 0.0]),
            ..VolumeMaskParams::default()
        }))
        .expect("a mask");
    link(&mut document.graph, mask, PinKind::Mask, force);
    let compiled = document.compile().expect("the document compiles");
    let region = compiled.forces[0].region;
    assert_eq!(region.kind, 2, "a sphere mask gives a sphere region");
}

#[test]
fn a_force_with_no_shape_and_no_mask_keeps_the_whole_box() {
    let (document, _) = scene(ForceParams::default());
    let compiled = document.compile().expect("the document compiles");
    let region = compiled.forces[0].region;
    assert_eq!(region.kind, 0, "an unmasked force is not cut at all");
    assert!(!region.is_set());
}

#[test]
fn the_new_kinds_are_in_the_add_node_list() {
    assert_eq!(ForceKind::ALL.len(), 9);
    for kind in new_kinds() {
        assert!(
            ForceKind::ALL.contains(&kind),
            "{} is in the kind menu",
            kind.label()
        );
    }
    assert_eq!(ForceFalloff::ALL.len(), 3);
    assert_eq!(ShapeKind::Sphere.label(), "sphere");
}
