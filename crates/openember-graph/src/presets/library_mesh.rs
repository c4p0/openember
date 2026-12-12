//! The two mesh presets: a flame out of a funnel and smoke over a chalice.
//!
//! Both read a small OBJ shipped in `assets/meshes`, written for this repo.

use crate::params::{EmitterParams, MeshShape, RenderParams, ShapeParams, SimulationParams};
use crate::pin::PinKind;
use crate::{Document, Graph, NodeKind};

use super::library::base_sim;
use super::{link, ranged};

/// Turbulence seed the other library presets use.
const SEED: u32 = 2_654_435_769;

/// The funnel file, relative to the working folder.
pub const FUNNEL: &str = "assets/meshes/funnel.obj";
/// The chalice file, relative to the working folder.
pub const CHALICE: &str = "assets/meshes/chalice.obj";

/// Adds a Shape and an Emitter fed by it. Returns the emitter node.
fn source(graph: &mut Graph, shape: ShapeParams, emitter: EmitterParams) -> crate::NodeId {
    let shape_node = graph
        .add_node(NodeKind::Shape(shape.clone()))
        .expect("a shape always fits");
    let emitter_node = graph
        .add_node(NodeKind::Emitter(emitter))
        .expect("an emitter always fits");
    link(graph, shape_node, PinKind::Shape, emitter_node);
    emitter_node
}

/// A warm fire look.
fn fire_render() -> RenderParams {
    RenderParams {
        ramp: "fire".to_string(),
        blackbody_ramp_position: 1.2,
        emission_strength: 1.6,
        exposure: 2.2,
        ..RenderParams::default()
    }
}

/// A cool smoke look.
fn smoke_render() -> RenderParams {
    RenderParams {
        ramp: "smoke".to_string(),
        blackbody_ramp_position: 2.4,
        emission_strength: 0.0,
        ambient_light: 0.0,
        exposure: 3.2,
        ..RenderParams::default()
    }
}

/// A flame rising out of the funnel.
///
/// The funnel emits from its own surface, so the flame takes the shape of the
/// cone: wide at the mouth, narrow as it leaves the top.
pub fn funnel_flame_document() -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(SimulationParams {
            buoyancy: 3.0,
            vorticity_confinement: 1.1,
            smoke_dissipation: 0.06,
            temperature_dissipation: 0.2,
            pressure_iterations: 20,
            substeps: 2,
            grid_resolution: 128,
            frame_rate: 60.0,
            turbulence: 0.8,
            turbulence_seed: SEED,
            confinement: 0.6,
            ..base_sim()
        }))
        .expect("the graph has no Simulation node yet");

    let mut shape = ShapeParams::sphere(0.12, [0.0, -0.30, 0.0]);
    shape.mesh = MeshShape::emit(FUNNEL, 3_000, [0.0, -0.42, 0.0], 1.0).with_injection(0.75, 2.4);
    let emitter_node = source(
        &mut graph,
        shape.clone(),
        EmitterParams {
            fuel: 12.0,
            temperature: 2.6,
            velocity: [0.0, 1.0, 0.0],
            velocity_rate: 0.6,
            shape,
            ..EmitterParams::default()
        },
    );
    link(&mut graph, emitter_node, PinKind::Emitter, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(fire_render()))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    ranged(Document::new("funnel_flame", graph), 40, 130)
}

/// Smoke pouring over the chalice rim.
///
/// The same surface emitter, with cool smoke and no rise, so the plume spills
/// over the lip instead of standing straight up.
pub fn chalice_smoke_document() -> Document {
    let mut graph = Graph::default();
    let simulation = graph
        .add_node(NodeKind::Simulation(SimulationParams {
            buoyancy: 1.2,
            vorticity_confinement: 0.9,
            smoke_dissipation: 0.02,
            temperature_dissipation: 0.6,
            pressure_iterations: 20,
            substeps: 2,
            grid_resolution: 128,
            frame_rate: 60.0,
            turbulence: 1.0,
            turbulence_seed: SEED,
            confinement: 0.5,
            ..base_sim()
        }))
        .expect("the graph has no Simulation node yet");

    let mut shape = ShapeParams::sphere(0.12, [0.0, -0.20, 0.0]);
    shape.mesh = MeshShape::emit(CHALICE, 4_000, [0.0, -0.26, 0.0], 1.7).with_injection(1.0, 0.0);
    let emitter_node = source(
        &mut graph,
        shape.clone(),
        EmitterParams {
            fuel: 20.0,
            temperature: 0.05,
            velocity: [0.0, 0.5, 0.0],
            velocity_rate: 0.15,
            shape,
            ..EmitterParams::default()
        },
    );
    link(&mut graph, emitter_node, PinKind::Emitter, simulation);
    let render_node = graph
        .add_node(NodeKind::Render(smoke_render()))
        .expect("a render node always fits");
    link(&mut graph, simulation, PinKind::Simulation, render_node);
    ranged(Document::new("chalice_smoke", graph), 40, 130)
}
