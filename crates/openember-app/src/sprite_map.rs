//! The particle emitters of the graph, as camera-facing sprites.

use openember_graph::sample::sprite_puffs;
use openember_graph::{Graph, NodeKind};
use openember_render::SpriteInstance;

/// Every particle emitter's puffs at `time`, in seconds, and the roundness and
/// sharpness of the falloff, taken from the first emitter.
///
/// None when the graph has no particle emitter that glows, so the app draws no
/// sprite pass at all.
pub fn sprites(graph: &Graph, time: f32) -> Option<(Vec<SpriteInstance>, [f32; 2])> {
    let mut list = Vec::new();
    let mut style = [1.0, 0.5];
    let mut first = true;
    for node in graph.nodes() {
        let NodeKind::ParticleEmitter(params) = &node.kind else {
            continue;
        };
        if params.brightness <= 0.0 {
            continue;
        }
        if first {
            style = [params.roundness, params.sharpness];
            first = false;
        }
        for puff in sprite_puffs(params, time) {
            let radius = puff.radius * params.size_scale.max(0.0);
            list.push(SpriteInstance::new(
                puff.at,
                radius,
                puff.life,
                params.brightness,
            ));
        }
    }
    if list.is_empty() {
        None
    } else {
        Some((list, style))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_graph_without_particles_draws_no_sprites() {
        let graph = Graph::default();
        assert!(sprites(&graph, 1.0).is_none());
    }
}
