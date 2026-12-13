//! The processing nodes between the solver and the render.
//!
//! The chain runs from the Simulation node through the processing nodes and
//! ends at the Render node's Volume input, so the order on the canvas is the
//! order the volume goes through them.

use openember_graph::{
    BlurParams, Direction, Graph, NodeKind, PinKind, RemapParams, TransformParams,
};

#[cfg(test)]
use openember_graph::{Pin, PinRef};
use openember_render::LookSettings;

/// One step of the processing chain, in the order it runs.
#[derive(Clone, Debug, PartialEq)]
pub enum VolumeOp {
    /// A soft blur over the density and the temperature.
    Blur(BlurParams),
    /// A stretch of the density between two levels.
    Remap(RemapParams),
    /// A move, a turn and a scale of the whole volume.
    Transform(TransformParams),
}

/// The processing chain wired into the render, in running order.
pub fn ops(graph: &Graph) -> Vec<VolumeOp> {
    let Some(render) = graph.nodes().iter().find_map(|node| match &node.kind {
        NodeKind::Render(_) => Some(node.id),
        _ => None,
    }) else {
        return Vec::new();
    };
    // Start at what feeds the render, then walk back to the solver.
    let mut tail = None;
    for link in graph.links() {
        if link.to.node == render
            && link.to.pin.direction == Direction::Input
            && matches!(link.to.pin.kind, PinKind::Simulation | PinKind::Volume)
        {
            tail = Some(link.from.node);
        }
    }
    let mut chain = Vec::new();
    let mut current = tail;
    while let Some(id) = current {
        let Some(node) = graph.node(id) else {
            break;
        };
        match &node.kind {
            NodeKind::Blur(params) => chain.push(VolumeOp::Blur(params.clone())),
            NodeKind::Remap(params) => chain.push(VolumeOp::Remap(params.clone())),
            NodeKind::Transform(params) => chain.push(VolumeOp::Transform(params.clone())),
            _ => break,
        }
        current = graph
            .links()
            .iter()
            .find(|link| {
                link.to.node == id
                    && link.to.pin.direction == Direction::Input
                    && matches!(link.to.pin.kind, PinKind::Simulation | PinKind::Volume)
            })
            .map(|link| link.from.node);
    }
    // The walk went from the render back to the solver, so the run order is the
    // other way round.
    chain.reverse();
    chain
}

/// Writes the chain into `look`. True when a processing node changed the look.
pub fn apply(graph: &Graph, look: &mut LookSettings) -> bool {
    let chain = ops(graph);
    if chain.is_empty() {
        return false;
    }
    for op in chain {
        match op {
            VolumeOp::Blur(params) => {
                look.blur_on = u32::from(params.is_on());
                look.blur_radius = params.radius.max(0.0);
                look.blur_passes = params.passes_or_default();
            }
            VolumeOp::Remap(params) => {
                look.remap_on = 1;
                look.remap_low = params.low;
                look.remap_high = params.high;
                look.remap_curve = params.curve.max(0.05);
                look.remap_clamp = u32::from(params.clamp);
            }
            VolumeOp::Transform(params) => {
                look.xform_on = u32::from(params.is_on());
                look.xform_position = params.position;
                look.xform_rotation = params.rotation.map(f32::to_radians);
                look.xform_scale = params.safe_scale();
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::{RenderParams, SimulationParams};

    fn chain_graph() -> (Graph, openember_graph::NodeId, openember_graph::NodeId) {
        let mut graph = Graph::default();
        let simulation = graph
            .add_node(NodeKind::Simulation(SimulationParams::default()))
            .expect("a simulation");
        let render = graph
            .add_node(NodeKind::Render(RenderParams::default()))
            .expect("a render");
        (graph, simulation, render)
    }

    #[test]
    fn an_empty_chain_leaves_the_look_alone() {
        let (graph, _simulation, _render) = chain_graph();
        let mut look = LookSettings::fire();
        let before = look.pack();
        assert!(!apply(&graph, &mut look));
        assert_eq!(look.pack(), before);
    }

    #[test]
    fn the_chain_runs_in_the_order_it_is_wired() {
        let (mut graph, simulation, render) = chain_graph();
        let blur = graph
            .add_node(NodeKind::Blur(BlurParams {
                radius: 1.5,
                passes: 3,
            }))
            .expect("a blur");
        let remap = graph
            .add_node(NodeKind::Remap(RemapParams {
                low: 0.1,
                high: 2.0,
                curve: 1.5,
                clamp: false,
            }))
            .expect("a remap");
        let transform = graph
            .add_node(NodeKind::Transform(TransformParams {
                position: [0.1, -0.2, 0.3],
                rotation: [0.0, 90.0, 0.0],
                scale: [0.5, 2.0, 0.5],
            }))
            .expect("a transform");
        // Simulation -> Blur -> Remap -> Transform -> Render.
        let mut wire = |from, kind: PinKind, to| {
            graph
                .add_link(
                    PinRef::new(from, Pin::output(kind)),
                    PinRef::new(to, Pin::input(kind)),
                )
                .expect("a valid link");
        };
        wire(simulation, PinKind::Simulation, blur);
        wire(blur, PinKind::Volume, remap);
        wire(remap, PinKind::Volume, transform);
        wire(transform, PinKind::Volume, render);
        let chain = ops(&graph);
        assert_eq!(chain.len(), 3, "{chain:?}");
        assert!(matches!(chain[0], VolumeOp::Blur(_)));
        assert!(matches!(chain[1], VolumeOp::Remap(_)));
        assert!(matches!(chain[2], VolumeOp::Transform(_)));
        let mut look = LookSettings::fire();
        assert!(apply(&graph, &mut look));
        assert_eq!(look.blur_on, 1);
        assert_eq!(look.blur_passes, 3);
        assert_eq!(look.remap_on, 1);
        assert_eq!(look.remap_clamp, 0, "the clamp switch is off");
        assert_eq!(look.xform_on, 1);
        assert!((look.xform_rotation[1] - std::f32::consts::FRAC_PI_2).abs() < 1.0e-5);
        assert!((look.xform_scale[1] - 2.0).abs() < 1.0e-6);
    }
}
