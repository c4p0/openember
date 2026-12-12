//! Turns a graph into the frozen solver parameters, an emitter list and a
//! force list.

mod colliders;
mod forces;
mod masks;

use openember_core::SimParams;

use crate::masks::CompiledMask;
use crate::params::{ColliderParams, Mask, ShapeParams};
use crate::pin::{Pin, PinKind};
use crate::{Graph, GraphError, NodeId, NodeKind, PinRef, RenderParams};

/// One emitter, ready for the app to inject.
#[derive(Clone, Debug, PartialEq)]
pub struct EmitterSource {
    /// Name of the Emitter node.
    pub name: String,
    /// Shape of the source volume.
    pub shape: ShapeParams,
    /// Fuel injected per second.
    pub fuel: f32,
    /// Temperature injected per second.
    pub temperature: f32,
    /// Seconds before the emitter fires.
    pub start_time: f32,
    /// Seconds the emitter fires; `None` is the whole run.
    pub duration: Option<f32>,
    /// Direction of the push on the injected fuel.
    pub velocity: [f32; 3],
    /// Speed of that push in metres per second.
    pub velocity_rate: f32,
    /// Region that limits injection.
    pub mask: Mask,
}

impl EmitterSource {
    /// True when the emitter fires at `time`, in seconds since the run start.
    pub fn is_active(&self, time: f32) -> bool {
        if time < self.start_time {
            return false;
        }
        match self.duration {
            Some(duration) => time <= self.start_time + duration,
            None => true,
        }
    }

    /// Fuel load per cell: fuel alone, clamped to a usable range.
    ///
    /// Temperature no longer scales the fuel, so two emitters with the same
    /// fuel give the same density and differ in heat alone.
    pub fn load(&self) -> f32 {
        self.fuel.clamp(0.0, 4.0)
    }
}

use colliders::collect_colliders;
pub use forces::CompiledForce;
use forces::collect_forces;
use masks::collect_masks;

/// What the app needs to run the document.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledGraph {
    /// Frozen solver parameters.
    pub params: SimParams,
    /// Emitters, in node id order.
    pub emitters: Vec<EmitterSource>,
    /// Forces, in node id order.
    pub forces: Vec<CompiledForce>,
    /// Colliders, in node id order. Voxelise them with `voxelise`.
    pub colliders: Vec<ColliderParams>,
    /// Volume masks, upstream masks first.
    pub masks: Vec<CompiledMask>,
    /// Look of the Render node, or its default when no Render node is linked.
    pub render: RenderParams,
    /// Cells along one axis of the grid.
    pub resolution: u32,
}

/// Compiles the graph. One Simulation node is required.
pub fn compile(graph: &Graph) -> Result<CompiledGraph, GraphError> {
    graph.validate()?;
    let sim_node = graph.simulation().ok_or(GraphError::NoSimulation)?;
    let NodeKind::Simulation(sim) = &sim_node.kind else {
        return Err(GraphError::NoSimulation);
    };
    let sim_id = sim_node.id;

    let emitters = collect_emitters(graph, sim_id);
    let forces = collect_forces(graph, sim_id);
    let colliders = collect_colliders(graph, sim_id);
    let masks = collect_masks(graph, sim_id);
    let render = render_of(graph, sim_id);
    Ok(CompiledGraph {
        params: sim.to_sim_params(),
        emitters,
        forces,
        colliders,
        masks,
        render,
        resolution: sim.grid_resolution,
    })
}

/// Every Emitter node linked to the Simulation input, by node id.
fn collect_emitters(graph: &Graph, sim: NodeId) -> Vec<EmitterSource> {
    let input = PinRef::new(sim, Pin::input(PinKind::Emitter));
    let mut ids: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    ids.sort_unstable();
    ids.dedup();

    ids.into_iter()
        .filter_map(|id| {
            let node = graph.node(id)?;
            let NodeKind::Emitter(params) = &node.kind else {
                return None;
            };
            Some(EmitterSource {
                name: node.name.clone(),
                shape: linked_shape(graph, id).unwrap_or_else(|| params.shape.clone()),
                fuel: params.fuel,
                temperature: params.temperature,
                start_time: params.start_time,
                duration: params.duration,
                velocity: params.velocity,
                velocity_rate: params.velocity_rate,
                mask: params.mask,
            })
        })
        .collect()
}

/// The first Shape node linked to a node, by node id.
pub(super) fn linked_shape(graph: &Graph, emitter: NodeId) -> Option<ShapeParams> {
    let input = PinRef::new(emitter, Pin::input(PinKind::Shape));
    let mut ids: Vec<NodeId> = graph
        .links_into(input)
        .iter()
        .map(|link| link.from.node)
        .collect();
    ids.sort_unstable();
    ids.into_iter().find_map(|id| match &graph.node(id)?.kind {
        NodeKind::Shape(shape) => Some(shape.clone()),
        _ => None,
    })
}

/// The Render node fed by the Simulation output, or its default.
fn render_of(graph: &Graph, sim: NodeId) -> RenderParams {
    let output = PinRef::new(sim, Pin::output(PinKind::Simulation));
    let mut ids: Vec<NodeId> = graph
        .links_out_of(output)
        .iter()
        .map(|link| link.to.node)
        .collect();
    ids.sort_unstable();
    ids.into_iter()
        .find_map(|id| match &graph.node(id)?.kind {
            NodeKind::Render(render) => Some(render.clone()),
            _ => None,
        })
        .unwrap_or_default()
}
