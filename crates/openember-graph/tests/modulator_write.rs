//! The modulator write: a modulator adds its output to a chosen parameter of
//! another node, the document keeps its typed value, and a missing target
//! writes nothing.

use openember_graph::params::{
    EmitterParams, ForceParams, ModulatorKind, ModulatorParams, ParticleParams, WaveShape,
    WritePath, WriteTarget,
};
use openember_graph::{Document, Graph, NodeKind, modulator_writes};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0e-4
}

/// A graph with one emitter of fuel 2 and one modulator writing onto it.
fn scene(target: Option<WritePath>) -> (Graph, openember_graph::NodeId, openember_graph::NodeId) {
    let mut graph = Graph::default();
    let emitter = graph
        .add_node(NodeKind::Emitter(EmitterParams {
            fuel: 2.0,
            rate: 1.0,
            ..EmitterParams::default()
        }))
        .expect("an emitter always fits");
    let modulator = graph
        .add_node(NodeKind::Modulator(ModulatorParams {
            kind: ModulatorKind::Constant,
            value: 3.0,
            amount: 0.5,
            target: target.map(|path| WriteTarget {
                node: emitter,
                path,
            }),
            ..ModulatorParams::default()
        }))
        .expect("a modulator always fits");
    (graph, emitter, modulator)
}

#[test]
fn a_modulator_writes_its_output_onto_the_chosen_parameter() {
    let (graph, emitter, _) = scene(Some(WritePath::EmitterFuel));
    let writes = modulator_writes(&graph, 0.0, 60.0);
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].node, emitter);
    assert_eq!(writes[0].path, WritePath::EmitterFuel);
    // 2 of fuel plus 3 of output at half amount.
    assert!(near(writes[0].value, 3.5), "got {}", writes[0].value);
}

#[test]
fn the_write_does_not_drift_over_the_frames() {
    let (graph, _, _) = scene(Some(WritePath::EmitterFuel));
    let first = modulator_writes(&graph, 12.0, 60.0);
    let second = modulator_writes(&graph, 12.0, 60.0);
    assert_eq!(first, second);
    // The node keeps the value the artist typed.
    let emitter = graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Emitter(params) => Some(params.fuel),
            _ => None,
        })
        .expect("the emitter is there");
    assert!(near(emitter, 2.0));
}

#[test]
fn a_modulator_with_no_target_writes_nothing() {
    let (graph, _, _) = scene(None);
    assert!(modulator_writes(&graph, 0.0, 60.0).is_empty());
}

#[test]
fn an_oscillator_modulator_swings_the_value() {
    let (mut graph, emitter, id) = scene(Some(WritePath::EmitterFuel));
    if let Some(node) = graph.node_mut(id)
        && let NodeKind::Modulator(params) = &mut node.kind
    {
        params.kind = ModulatorKind::Oscillator;
        params.shape = WaveShape::Sine;
        params.rate = 1.0;
        params.value = 2.0;
        params.amount = 1.0;
    }
    // A quarter cycle gives the peak: 2 + 2.
    let writes = modulator_writes(&graph, 15.0, 60.0);
    assert_eq!(writes[0].node, emitter);
    assert!(near(writes[0].value, 4.0), "got {}", writes[0].value);
    // Three quarters of a cycle gives the trough: 2 - 2.
    let writes = modulator_writes(&graph, 45.0, 60.0);
    assert!(near(writes[0].value, 0.0), "got {}", writes[0].value);
}

#[test]
fn the_path_must_belong_to_the_target_kind() {
    let (graph, _, _) = scene(Some(WritePath::ParticleRate));
    // An emitter has no particle rate, so nothing is written.
    assert!(modulator_writes(&graph, 0.0, 60.0).is_empty());
}

#[test]
fn a_particle_rate_and_a_force_strength_can_both_be_written() {
    let mut graph = Graph::default();
    let puffs = graph
        .add_node(NodeKind::ParticleEmitter(ParticleParams {
            rate: 100.0,
            ..ParticleParams::default()
        }))
        .expect("a particle emitter always fits");
    let force = graph
        .add_node(NodeKind::Force(ForceParams {
            strength: 1.0,
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    for (index, (node, path)) in [
        (puffs, WritePath::ParticleRate),
        (force, WritePath::ForceStrength),
    ]
    .into_iter()
    .enumerate()
    {
        graph
            .add_node(NodeKind::Modulator(ModulatorParams {
                kind: ModulatorKind::Constant,
                value: (index + 1) as f32,
                amount: 1.0,
                target: Some(WriteTarget { node, path }),
                ..ModulatorParams::default()
            }))
            .expect("a modulator always fits");
    }
    let writes = modulator_writes(&graph, 0.0, 60.0);
    assert_eq!(writes.len(), 2);
    let rate = writes
        .iter()
        .find(|write| write.path == WritePath::ParticleRate)
        .expect("the particle rate");
    assert!(near(rate.value, 101.0), "got {}", rate.value);
    let strength = writes
        .iter()
        .find(|write| write.path == WritePath::ForceStrength)
        .expect("the force strength");
    assert!(near(strength.value, 3.0), "got {}", strength.value);
}

#[test]
fn the_target_survives_a_saved_scene() {
    let (graph, emitter, _) = scene(Some(WritePath::EmitterFuel));
    let document = Document::new("written", graph);
    let json = document.to_json().expect("the scene writes");
    let back = Document::parse_json(&json).expect("the scene reads");
    let target = back
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Modulator(params) => params.target,
            _ => None,
        })
        .expect("the target came back");
    assert_eq!(target.node, emitter);
    assert_eq!(target.path, WritePath::EmitterFuel);
}
