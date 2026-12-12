//! The force list and the force-mask chain.

use std::collections::HashSet;

use crate::params::{ChannelMask, ForceKind};
use crate::pin::{Pin, PinKind};
use crate::{Graph, NodeId, NodeKind, PinRef};

/// One force, ready for the app to apply every substep.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledForce {
    /// Name of the Force node.
    pub name: String,
    /// Force kind.
    pub kind: ForceKind,
    /// Strength in metres per second squared.
    pub strength: f32,
    /// Spatial scale of the noise, in metres.
    pub scale: f32,
    /// How fast the noise moves, in cycles per second.
    pub speed: f32,
    /// Octaves of noise, 1 to 4.
    pub octaves: u32,
    /// Radius of the vortex swirl in metres.
    pub radius: f32,
    /// Size of the box the force acts in, in metres.
    pub size: [f32; 3],
    /// Soft edge of that box, 0 sharp to 1 faded from the centre.
    pub falloff: f32,
    /// Vortex pull, -1 in to +1 out.
    pub pull: f32,
    /// Centre in metres from the box centre.
    pub centre: [f32; 3],
    /// Push vector, turned by the node rotation and normalised.
    pub axis: [f32; 3],
    /// True pulls towards the centre.
    pub attract: bool,
    /// Random seed for noise forces.
    pub seed: u32,
    /// Channels the force may touch, after the mask chain.
    pub mask: ChannelMask,
}

/// Every Force node linked to the Simulation input, by node id.
pub(super) fn collect_forces(graph: &Graph, sim: NodeId) -> Vec<CompiledForce> {
    forces_into(graph, sim)
}

/// Every Force node linked to any node's force input, by node id.
pub(super) fn forces_into(graph: &Graph, node: NodeId) -> Vec<CompiledForce> {
    let input = PinRef::new(node, Pin::input(PinKind::Force));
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
            let NodeKind::Force(params) = &node.kind else {
                return None;
            };
            Some(CompiledForce {
                name: node.name.clone(),
                kind: params.kind,
                strength: params.strength,
                scale: params.scale,
                speed: params.speed,
                octaves: params.octaves.clamp(1, 4),
                radius: params.radius,
                size: params.size,
                falloff: params.falloff.clamp(0.0, 1.0),
                pull: params.pull_amount(),
                centre: params.position,
                axis: params.vector(),
                attract: params.attract,
                seed: params.seed,
                mask: chained_mask(graph, id, params.mask),
            })
        })
        .collect()
}

/// The node's own mask, ANDed with every mask upstream through Force links.
///
/// A Force linked to another Force is limited by the one before it, which is
/// the force-mask chain. A cycle cannot be stored, and the visited set guards
/// a file that was edited by hand.
fn chained_mask(graph: &Graph, start: NodeId, own: ChannelMask) -> ChannelMask {
    let mut mask = own;
    let mut seen = HashSet::new();
    let mut current = start;
    while seen.insert(current) {
        let input = PinRef::new(current, Pin::input(PinKind::Force));
        let Some(link) = graph.links_into(input).first().copied() else {
            break;
        };
        let Some(node) = graph.node(link.from.node) else {
            break;
        };
        let NodeKind::Force(params) = &node.kind else {
            break;
        };
        mask = mask.and(params.mask);
        current = link.from.node;
    }
    mask
}
