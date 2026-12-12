//! Writes every modulator value into the parameters it drives, once a frame.
//!
//! The document keeps the typed value, and this module reads that value as the
//! base each frame. The result goes into the compiled copies the solver uses,
//! so the document is never changed by a modulator and nothing drifts.
//!
//! A link from a Modulator's Mod output into a Force, an Emitter or a Shape
//! drives three things: the force strength, the emitter rate, and the size of
//! the emitter's shape.

use openember_graph::params::ShapeParams;
use openember_graph::{
    CompiledForce, EmitterSource, Graph, NodeId, NodeKind, Pin, PinKind, PinRef,
};

/// The value a modulator wired into `target` gives this frame, when one is.
pub fn linked(graph: &Graph, target: NodeId, frame: f32) -> Option<f32> {
    let pin = PinRef::new(target, Pin::input(PinKind::Modulator));
    let source = graph.links_into(pin).first()?.from.node;
    Some(openember_graph::modulator_value(graph, source, frame, 60.0))
}

/// The shaped base of an emitter: a linked Shape node wins, else its own shape.
fn shape_base(graph: &Graph, emitter: NodeId) -> Option<(ShapeParams, NodeId)> {
    let pin = PinRef::new(emitter, Pin::input(PinKind::Shape));
    if let Some(link) = graph.links_into(pin).first()
        && let Some(node) = graph.node(link.from.node)
        && let NodeKind::Shape(shape) = &node.kind
    {
        return Some((shape.clone(), link.from.node));
    }
    let node = graph.node(emitter)?;
    match &node.kind {
        NodeKind::Emitter(params) => Some((params.shape.clone(), emitter)),
        NodeKind::ParticleEmitter(params) => Some((params.shape.clone(), emitter)),
        _ => None,
    }
}

/// A shape with its size scaled by `factor`, never below zero.
fn scaled(mut shape: ShapeParams, factor: f32) -> ShapeParams {
    let factor = factor.max(0.0);
    shape.radius *= factor;
    shape.size = shape.size.map(|value| value * factor);
    shape.height *= factor;
    shape
}

/// Writes the modulated values into the compiled forces and emitters.
pub fn apply(
    graph: &Graph,
    frame: f32,
    forces: &mut [CompiledForce],
    emitters: &mut [EmitterSource],
) {
    for force in forces.iter_mut() {
        let Some(node) = graph.node(force.node) else {
            continue;
        };
        let NodeKind::Force(params) = &node.kind else {
            continue;
        };
        if let Some(value) = linked(graph, force.node, frame) {
            force.strength = (params.strength + value).max(0.0);
        }
    }
    for emitter in emitters.iter_mut() {
        if let Some(value) = linked(graph, emitter.node, frame) {
            let rate = (emitter.velocity_rate * (1.0 + value)).max(0.0);
            emitter.velocity_rate = rate;
        }
        let Some((base, source)) = shape_base(graph, emitter.node) else {
            continue;
        };
        if let Some(value) = linked(graph, source, frame) {
            emitter.shape = scaled(base, 1.0 + value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::params::{ModulatorParams, WaveShape};

    /// A document with one force, one emitter and one shape, each driven by its
    /// own oscillator.
    fn scene() -> openember_graph::Document {
        use openember_graph::params::{EmitterParams, ForceParams, ShapeParams};
        let mut graph = Graph::default();
        let sim = graph
            .add_node(NodeKind::Simulation(Default::default()))
            .expect("one simulation");
        let force = graph
            .add_node(NodeKind::Force(ForceParams {
                strength: 2.0,
                ..ForceParams::default()
            }))
            .expect("a force");
        let emitter = graph
            .add_node(NodeKind::Emitter(EmitterParams {
                velocity_rate: 1.0,
                shape: ShapeParams::sphere(0.2, [0.0, 0.0, 0.0]),
                ..EmitterParams::default()
            }))
            .expect("an emitter");
        let shape = graph
            .add_node(NodeKind::Shape(ShapeParams::sphere(0.2, [0.0, 0.0, 0.0])))
            .expect("a shape");
        graph
            .add_link(
                PinRef::new(force, Pin::output(PinKind::Force)),
                PinRef::new(sim, Pin::input(PinKind::Force)),
            )
            .expect("the force links");
        graph
            .add_link(
                PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                PinRef::new(sim, Pin::input(PinKind::Emitter)),
            )
            .expect("the emitter links");
        graph
            .add_link(
                PinRef::new(shape, Pin::output(PinKind::Shape)),
                PinRef::new(emitter, Pin::input(PinKind::Shape)),
            )
            .expect("the shape links");
        for target in [force, emitter, shape] {
            let osc = graph
                .add_node(NodeKind::Modulator(ModulatorParams::oscillator(
                    WaveShape::Sine,
                    1.0,
                    0.0,
                    1.0,
                )))
                .expect("an oscillator");
            graph
                .add_link(
                    PinRef::new(osc, Pin::output(PinKind::Modulator)),
                    PinRef::new(target, Pin::input(PinKind::Modulator)),
                )
                .expect("the modulator links");
        }
        openember_graph::Document::new("modulated", graph)
    }

    #[test]
    fn a_modulator_moves_the_force_the_rate_and_the_shape() {
        let document = scene();
        let compiled = document.compile().expect("the document compiles");
        let mut forces = compiled.forces;
        let mut emitters = compiled.emitters;
        // Sine at 0 frames is 0, so nothing moves.
        apply(&document.graph, 0.0, &mut forces, &mut emitters);
        assert!(
            (forces[0].strength - 2.0).abs() < 1.0e-4,
            "the base strength"
        );
        assert!(
            (emitters[0].velocity_rate - 1.0).abs() < 1.0e-4,
            "the base rate"
        );
        assert!(
            (emitters[0].shape.radius - 0.2).abs() < 1.0e-4,
            "the base size"
        );
        // A quarter of the way through the wave gives 1, so each doubles.
        apply(&document.graph, 15.0, &mut forces, &mut emitters);
        assert!((forces[0].strength - 3.0).abs() < 1.0e-3, "plus one");
        assert!(
            (emitters[0].velocity_rate - 2.0).abs() < 1.0e-3,
            "twice the rate"
        );
        assert!(
            (emitters[0].shape.radius - 0.4).abs() < 1.0e-3,
            "twice the size"
        );
    }

    #[test]
    fn the_document_keeps_its_typed_value_and_does_not_drift() {
        let document = scene();
        let compiled = document.compile().expect("the document compiles");
        let mut forces = compiled.forces;
        let mut emitters = compiled.emitters;
        for frame in [15.0, 0.0, 15.0, 15.0] {
            apply(&document.graph, frame, &mut forces, &mut emitters);
        }
        assert!(
            (forces[0].strength - 3.0).abs() < 1.0e-3,
            "the same frame gives the same value, got {}",
            forces[0].strength
        );
        let NodeKind::Force(params) = &document
            .graph
            .nodes()
            .iter()
            .find(|node| matches!(node.kind, NodeKind::Force(_)))
            .expect("the force is there")
            .kind
        else {
            panic!("the node is a force");
        };
        assert!(
            (params.strength - 2.0).abs() < 1.0e-6,
            "the document is untouched"
        );
    }
}
