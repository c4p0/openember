//! A preset that shows the Emitter's own Force and Mask pins.
//!
//! One emitter feeds the Simulation. The emitter carries its own wind, which
//! pushes only what that emitter injects, and its own box mask, which cuts the
//! top of the source. The Simulation has neither, so the plume leans from the
//! source alone.

use crate::Document;
use crate::params::{
    EmitterParams, ForceKind, ForceParams, MaskChannel, RenderParams, ShapeParams,
    SimulationParams, VolumeMaskParams,
};
use crate::pin::PinKind;
use crate::{Graph, NodeKind};

use super::library::{base_sim, smoke_look};
use super::{link, ranged};

/// A jet that leans, because its own wind and its own box mask are on the
/// Emitter and not on the Simulation.
pub fn split_jet_document() -> Document {
    let shape = ShapeParams::sphere(0.34, [0.0, -0.85, 0.0]);
    let source = EmitterParams {
        fuel: 16.0,
        temperature: 0.4,
        velocity: [0.0, 3.0, 0.0],
        velocity_rate: 2.0,
        shape: shape.clone(),
        ..EmitterParams::default()
    };
    let sim = SimulationParams {
        buoyancy: 2.6,
        vorticity_confinement: 1.2,
        turbulence: 1.0,
        smoke_dissipation: 0.02,
        pressure_iterations: 18,
        ..base_sim()
    };
    let look: RenderParams = smoke_look(3.2, [0.10, 0.10, 0.12], [0.02, 0.02, 0.03]);

    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(sim))
        .expect("the graph has no Simulation node yet");
    let primitive = graph
        .add_node(NodeKind::Shape(shape))
        .expect("a shape always fits");
    let emitter = graph
        .add_node(NodeKind::Emitter(source))
        .expect("an emitter always fits");
    link(&mut graph, primitive, PinKind::Shape, emitter);
    link(&mut graph, emitter, PinKind::Emitter, simulation);

    // The emitter's own wind: a steady push towards +x.
    let wind = graph
        .add_node(NodeKind::Force(ForceParams {
            kind: ForceKind::Wind,
            strength: 3.0,
            direction: [1.0, 0.15, 0.0],
            ..ForceParams::default()
        }))
        .expect("a force always fits");
    link(&mut graph, wind, PinKind::Force, emitter);

    // The emitter's own mask: a box that keeps only one side of the source.
    let mut mask = VolumeMaskParams {
        channel: MaskChannel::Density,
        strength: 0.0,
        invert: false,
        shape: ShapeParams::boxed([2.16, 2.16, 1.0], [0.0, 0.0, 0.55]),
    };
    mask.set_softness(0.06);
    let cut = graph
        .add_node(NodeKind::VolumeMask(mask))
        .expect("a mask always fits");
    link(&mut graph, cut, PinKind::Mask, emitter);

    let render = graph
        .add_node(NodeKind::Render(look))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render);

    ranged(Document::new("split_jet", graph), 0, 110)
}
