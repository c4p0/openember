//! The particle emitters of the graph, as camera-facing sprites.

use openember_graph::sample::sprite_puffs;
use openember_graph::{Graph, NodeKind};
use openember_render::SpriteInstance;

/// Every particle emitter's puffs at `time`, in seconds.
///
/// Each sprite carries the roundness and sharpness of its own emitter, so two
/// particle emitters in one graph can look different.
/// None when the graph has no particle emitter that glows, so the app draws no
/// sprite pass at all.
pub fn sprites(graph: &Graph, time: f32) -> Option<Vec<SpriteInstance>> {
    let mut list = Vec::new();
    for node in graph.nodes() {
        let NodeKind::ParticleEmitter(params) = &node.kind else {
            continue;
        };
        if params.brightness <= 0.0 {
            continue;
        }
        for puff in sprite_puffs(params, time) {
            let radius = puff.radius * params.size_scale.max(0.0);
            list.push(SpriteInstance::new(
                puff.at,
                radius,
                puff.life,
                params.brightness,
                params.roundness,
                params.sharpness,
            ));
        }
    }
    if list.is_empty() { None } else { Some(list) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::params::ParticleParams;
    use openember_graph::{Document, Graph, Pin, PinKind, PinRef};

    #[test]
    fn a_graph_without_particles_draws_no_sprites() {
        let graph = Graph::default();
        assert!(sprites(&graph, 1.0).is_none());
    }

    #[test]
    fn each_emitter_keeps_its_own_falloff() {
        let mut graph = Graph::default();
        let simulation = graph
            .add_node(openember_graph::NodeKind::Simulation(Default::default()))
            .expect("a simulation always fits");
        let mut widths = Vec::new();
        for roundness in [0.15f32, 0.95] {
            let params = ParticleParams {
                roundness,
                sharpness: 0.4,
                brightness: 1.0,
                ..ParticleParams::default()
            };
            let emitter = graph
                .add_node(openember_graph::NodeKind::ParticleEmitter(params))
                .expect("a particle emitter always fits");
            graph
                .add_link(
                    PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                    PinRef::new(simulation, Pin::input(PinKind::Emitter)),
                )
                .expect("the link fits");
            widths.push(roundness);
        }
        let document = Document::new("two_styles", graph);
        let list = sprites(&document.graph, 0.5).expect("sprites");
        let seen: Vec<f32> = list.iter().map(|sprite| sprite.roundness).collect();
        for width in widths {
            assert!(
                seen.iter().any(|value| (value - width).abs() < 1.0e-6),
                "the {width} falloff is missing from {seen:?}"
            );
        }
    }
}
