//! The particle emitter: it writes into the density and temperature fields,
//! its look survives a saved scene, and it is in the add-node list.

use openember_core::Grid;
use openember_graph::params::{ColourStop, ParticleParams, ShapeParams};
use openember_graph::{Document, Graph, NodeKind, Pin, PinKind, PinRef, emitter_fields};

const SIZE: u32 = 32;
const DOMAIN: f32 = 2.16;

fn grid() -> Grid {
    Grid {
        size: [SIZE; 3],
        cell_size: DOMAIN / SIZE as f32,
    }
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

/// A graph with one particle emitter at the bottom middle.
fn scene(params: ParticleParams) -> (Document, openember_graph::NodeId) {
    let mut graph = Graph::default();
    let sim = graph
        .add_node(NodeKind::Simulation(Default::default()))
        .expect("one simulation");
    let emitter = graph
        .add_node(NodeKind::ParticleEmitter(params))
        .expect("an emitter");
    link(&mut graph, emitter, PinKind::Emitter, sim);
    (Document::new("puffs", graph), emitter)
}

fn puffs() -> ParticleParams {
    ParticleParams {
        count: 300,
        life: 1.5,
        size: 0.08,
        fuel: 1.0,
        heat: 2.0,
        velocity: [0.0, 1.0, 0.0],
        velocity_rate: 1.0,
        spread: 0.1,
        shape: ShapeParams::sphere(0.15, [0.0, -0.7, 0.0]),
        ..ParticleParams::default()
    }
}

#[test]
fn a_particle_emitter_writes_density_and_temperature() {
    let (document, _) = scene(puffs());
    let compiled = document.compile().expect("the document compiles");
    assert_eq!(compiled.emitters.len(), 1);
    assert!(
        compiled.emitters[0].particles.is_some(),
        "the source knows it is a particle emitter"
    );
    let fields = emitter_fields(grid(), &compiled.emitters, 0.6);
    let density: f32 = fields.density.iter().sum();
    let heat: f32 = fields.temperature.iter().sum();
    assert!(density > 0.0, "the puffs add fuel, got {density}");
    assert!(heat > 0.0, "the puffs add heat, got {heat}");
}

#[test]
fn the_size_curve_and_the_colour_ramp_are_read() {
    let mut params = puffs();
    params.size_over_life = [0.1, 1.0, 0.5, 0.0];
    params.colour_over_life = vec![
        ColourStop::new(0.0, [1.0, 0.0, 0.0]),
        ColourStop::new(1.0, [0.0, 0.0, 1.0]),
    ];
    assert!((params.size_at(0.0) - 0.1).abs() < 1.0e-5);
    assert!((params.size_at(1.0) - 0.0).abs() < 1.0e-5);
    let start = params.colour_at(0.0);
    let end = params.colour_at(1.0);
    assert!(
        start[0] > 0.9 && start[2] < 0.1,
        "red at birth, got {start:?}"
    );
    assert!(end[2] > 0.9 && end[0] < 0.1, "blue at death, got {end:?}");
}

#[test]
fn the_particle_look_survives_a_saved_scene() {
    let mut params = puffs();
    params.lit = false;
    params.shadows = false;
    params.roundness = 0.25;
    params.sharpness = 0.75;
    params.size_over_life = [0.2, 0.9, 0.6, 0.1];
    params.colour_over_life = vec![
        ColourStop::new(0.0, [0.9, 0.8, 0.7]),
        ColourStop::new(1.0, [0.1, 0.1, 0.1]),
    ];
    let (document, emitter) = scene(params.clone());
    let json = document.to_json().expect("the scene writes");
    let back = Document::parse_json(&json).expect("the scene reads");
    let node = back.graph.node(emitter).expect("the node is back");
    let NodeKind::ParticleEmitter(read) = &node.kind else {
        panic!("the node came back as another kind");
    };
    assert_eq!(read, &params);
    assert!(!read.lit && !read.shadows);
    assert_eq!(read.colour_over_life.len(), 2);
}

#[test]
fn the_particle_emitter_is_in_the_add_node_list() {
    let kinds = NodeKind::catalogue();
    assert!(
        kinds
            .iter()
            .any(|kind| matches!(kind, NodeKind::ParticleEmitter(_))),
        "the add-node list offers the particle emitter"
    );
}
