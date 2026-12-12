//! The Primitive types and the four shape nodes: Transform, Blend, Modifier
//! and Noise. Each node folds into the shape a solver reads.

use openember_graph::params::{
    BlendMode, ShapeBlendParams, ShapeKind, ShapeModifierParams, ShapeNoiseParams, ShapeParams,
    ShapeSource, ShapeTransformParams,
};
use openember_graph::{
    Document, EmitterParams, Graph, NodeKind, Pin, PinKind, PinRef, shape_weight,
};

/// A graph with a Simulation, one Emitter fed by the given shape chain, and a
/// Render node.
fn document(kind: NodeKind) -> Document {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams::default()))
        .expect("an emitter");
    graph
        .add_link(
            PinRef::new(emitter, Pin::output(PinKind::Emitter)),
            PinRef::new(sim, Pin::input(PinKind::Emitter)),
        )
        .expect("emitter into simulation");
    let render = graph
        .add_node(NodeKind::Render(Default::default()))
        .expect("a render");
    graph
        .add_link(
            PinRef::new(sim, Pin::output(PinKind::Simulation)),
            PinRef::new(render, Pin::input(PinKind::Simulation)),
        )
        .expect("simulation into render");
    let shape = graph.add_node(kind).expect("a shape node");
    graph
        .add_link(
            PinRef::new(shape, Pin::output(PinKind::Shape)),
            PinRef::new(emitter, Pin::input(PinKind::Shape)),
        )
        .expect("shape into the emitter");
    Document::new("shape nodes", graph)
}

/// Links a second shape node into the first, on its shape input.
fn chain(document: &mut Document, from: NodeKind, into: openember_graph::NodeId) {
    let id = document.graph.add_node(from).expect("a shape node");
    document
        .graph
        .add_link(
            PinRef::new(id, Pin::output(PinKind::Shape)),
            PinRef::new(into, Pin::input(PinKind::Shape)),
        )
        .expect("shape into shape");
}

fn compiled_shape(document: &Document) -> ShapeParams {
    let compiled = document.compile().expect("the document compiles");
    compiled.emitters[0].shape.clone()
}

#[test]
fn the_new_primitives_hold_their_own_points() {
    // A cone is wide at the bottom and a point at the top.
    let cone = ShapeParams {
        kind: ShapeKind::Cone,
        radius: 0.3,
        height: 0.6,
        ..ShapeParams::default()
    };
    assert!(shape_weight(&cone, [0.0, -0.28, 0.0]) > 0.5, "wide base");
    assert_eq!(
        shape_weight(&cone, [0.2, 0.25, 0.0]),
        0.0,
        "the tip is thin"
    );

    // A plane is a thin plate in x and z, with nothing above it.
    let plane = ShapeParams {
        kind: ShapeKind::Plane,
        size: [0.8, 0.02, 0.8],
        shell: 0.02,
        ..ShapeParams::default()
    };
    assert!(shape_weight(&plane, [0.3, 0.0, -0.3]) > 0.0, "on the plate");
    assert_eq!(shape_weight(&plane, [0.0, 0.4, 0.0]), 0.0, "above it");

    // A capsule is a shaft with a round cap, so a point off the end is inside.
    let capsule = ShapeParams {
        kind: ShapeKind::Capsule,
        radius: 0.2,
        height: 0.4,
        ..ShapeParams::default()
    };
    assert!(shape_weight(&capsule, [0.0, 0.0, 0.0]) > 0.0, "the shaft");
    assert!(
        shape_weight(&capsule, [0.0, 0.3, 0.0]) > 0.0,
        "inside the round cap"
    );
    assert_eq!(shape_weight(&capsule, [0.0, 0.7, 0.0]), 0.0, "past the cap");
}

#[test]
fn a_transform_moves_the_shape_the_solver_sees() {
    let shape = ShapeParams::sphere(0.2, [0.0; 3]);
    let mut document = document(NodeKind::Shape(shape));
    let transform = document.graph.nodes()[3].id;
    document.graph.node_mut(transform).expect("the shape").kind =
        NodeKind::ShapeTransform(ShapeTransformParams {
            offset: [0.3, 0.1, 0.0],
            rotation: [0.0, 45.0, 0.0],
            scale: 2.0,
            shape: ShapeSource::sphere(),
        });
    let resolved = compiled_shape(&document);
    assert!(
        (resolved.position[0] - 0.3).abs() < 1.0e-6,
        "{:?}",
        resolved.position
    );
    assert!((resolved.position[1] - 0.1).abs() < 1.0e-6);
    assert!((resolved.rotation[1] - 45.0).abs() < 1.0e-6);
    assert!((resolved.scale - 2.0).abs() < 1.0e-6);
    // The point the shape covered before the turn is covered after it.
    assert!(shape_weight(&resolved, [0.3, 0.1, 0.0]) > 0.0);
}

#[test]
fn a_blend_takes_the_weight_of_the_second_shape() {
    let base = ShapeParams::sphere(0.15, [0.0; 3]);
    let mut document = document(NodeKind::ShapeBlend(ShapeBlendParams {
        mode: BlendMode::Union,
        weight: 1.0,
        second: ShapeSource {
            kind: ShapeKind::Sphere,
            radius: 0.15,
            position: [0.6, 0.0, 0.0],
            ..ShapeSource::default()
        },
    }));
    let blend = document.graph.nodes()[3].id;
    chain(&mut document, NodeKind::Shape(base), blend);
    let resolved = compiled_shape(&document);
    // The second shape sits 0.6 m to the right, so union covers it.
    assert!(
        shape_weight(&resolved, [0.6, 0.0, 0.0]) > 0.0,
        "union takes the second shape"
    );
    // Weight 0 removes it.
    if let Some(node) = document.graph.node_mut(blend)
        && let NodeKind::ShapeBlend(params) = &mut node.kind
    {
        params.weight = 0.0;
    }
    let resolved = compiled_shape(&document);
    assert_eq!(shape_weight(&resolved, [0.6, 0.0, 0.0]), 0.0);
}

#[test]
fn a_modifier_inflates_and_clips() {
    let base = ShapeParams::sphere(0.2, [0.0; 3]);
    let mut document = document(NodeKind::ShapeModifier(ShapeModifierParams {
        inflate: 0.1,
        sharpen: 1.0,
        clip_on: false,
        clip: ShapeSource::boxed(),
        shape: ShapeSource::sphere(),
    }));
    let modifier = document.graph.nodes()[3].id;
    chain(&mut document, NodeKind::Shape(base), modifier);
    let resolved = compiled_shape(&document);
    // 0.25 m out is outside a 0.2 m ball, and inside it once inflated by 0.1.
    assert!(shape_weight(&resolved, [0.25, 0.0, 0.0]) > 0.0, "inflated");
    // A clip region cuts the middle out.
    if let Some(node) = document.graph.node_mut(modifier)
        && let NodeKind::ShapeModifier(params) = &mut node.kind
    {
        params.clip_on = true;
        params.clip = ShapeSource {
            kind: ShapeKind::Sphere,
            radius: 0.2,
            position: [0.0; 3],
            ..ShapeSource::default()
        };
    }
    let resolved = compiled_shape(&document);
    assert_eq!(
        shape_weight(&resolved, [0.0, 0.0, 0.0]),
        0.0,
        "clipped core"
    );
}

#[test]
fn noise_moves_the_surface() {
    let base = ShapeParams::sphere(0.2, [0.0; 3]);
    let mut document = document(NodeKind::ShapeNoise(ShapeNoiseParams {
        amplitude: 0.06,
        frequency: 18.0,
        seed: 7,
        shape: ShapeSource::sphere(),
    }));
    let noise = document.graph.nodes()[3].id;
    chain(&mut document, NodeKind::Shape(base), noise);
    let resolved = compiled_shape(&document);
    // Just outside the smooth ball, some directions push out and some pull in.
    let mut out = 0;
    let mut inside = 0;
    for step in 0..64 {
        let angle = step as f32 / 64.0 * std::f32::consts::TAU;
        let point = [0.21 * angle.cos(), 0.21 * angle.sin(), 0.0];
        if shape_weight(&resolved, point) > 0.0 {
            inside += 1;
        } else {
            out += 1;
        }
    }
    assert!(inside > 0, "some of the ring is pushed out");
    assert!(out > 0, "some of the ring is pulled in");
}

#[test]
fn a_saved_scene_with_shape_nodes_reloads() {
    let base = ShapeParams {
        kind: ShapeKind::Capsule,
        radius: 0.18,
        height: 0.5,
        ..ShapeParams::default()
    };
    let mut document = document(NodeKind::ShapeNoise(ShapeNoiseParams {
        amplitude: 0.05,
        frequency: 9.0,
        seed: 3,
        shape: ShapeSource::sphere(),
    }));
    let noise = document.graph.nodes()[3].id;
    chain(&mut document, NodeKind::Shape(base), noise);
    let json = document.to_json().expect("the scene writes");
    let back = Document::parse_json(&json).expect("the scene reads");
    let kinds: Vec<String> = back
        .graph
        .nodes()
        .iter()
        .map(|node| node.kind.label().to_string())
        .collect();
    assert!(kinds.contains(&"Shape: Noise".to_string()), "{kinds:?}");
    let resolved = compiled_shape(&back);
    assert_eq!(resolved.kind, ShapeKind::Capsule);
    assert!((resolved.noise.amplitude - 0.05).abs() < 1.0e-6);
    assert_eq!(resolved.noise.seed, 3);
}
