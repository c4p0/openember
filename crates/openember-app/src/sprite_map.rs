//! The particle emitters of the graph, as camera-facing sprites or as dots.

use openember_graph::sample::sprite_puffs;
use openember_graph::{Graph, NodeKind, ParticleRender};
use openember_render::SpriteInstance;

/// Every particle emitter's puffs at `time`, in seconds.
///
/// Each sprite carries the roundness and sharpness of its own emitter, so two
/// particle emitters in one graph can look different. A point emitter draws
/// small hard dots instead of soft cards. `show` is the Particles row of the
/// view menu: when it is off, no sprite pass is drawn at all.
/// None when the graph has no particle emitter that glows.
pub fn sprites(graph: &Graph, time: f32, show: bool) -> Option<Vec<SpriteInstance>> {
    if !show {
        return None;
    }
    let mut list = Vec::new();
    for node in graph.nodes() {
        let NodeKind::ParticleEmitter(params) = &node.kind else {
            continue;
        };
        if params.brightness <= 0.0 {
            continue;
        }
        for puff in sprite_puffs(params, time) {
            let (radius, roundness, sharpness) = match params.render {
                // A point is a small, crisp dot: the same pass, a harder
                // shape, so the puffs read as sparks or grains.
                ParticleRender::Point => {
                    (puff.radius * params.size_scale.max(0.0) * 0.35, 0.1, 1.0)
                }
                ParticleRender::Sprite => (
                    puff.radius * params.size_scale.max(0.0),
                    params.roundness,
                    params.sharpness,
                ),
            };
            list.push(SpriteInstance::new(
                puff.at,
                radius,
                puff.life,
                params.brightness,
                roundness,
                sharpness,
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
        assert!(sprites(&graph, 1.0, true).is_none());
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
        let list = sprites(&document.graph, 0.5, true).expect("sprites");
        let seen: Vec<f32> = list.iter().map(|sprite| sprite.roundness).collect();
        for width in widths {
            assert!(
                seen.iter().any(|value| (value - width).abs() < 1.0e-6),
                "the {width} falloff is missing from {seen:?}"
            );
        }
    }

    #[test]
    fn the_particles_row_hides_the_sprite_pass() {
        let document = openember_graph::presets::sparks_document();
        assert!(sprites(&document.graph, 0.5, true).is_some());
        assert!(sprites(&document.graph, 0.5, false).is_none());
    }

    #[test]
    fn a_point_emitter_draws_a_harder_smaller_dot() {
        let mut graph = Graph::default();
        let simulation = graph
            .add_node(openember_graph::NodeKind::Simulation(Default::default()))
            .expect("a simulation always fits");
        let sprite = graph
            .add_node(openember_graph::NodeKind::ParticleEmitter(
                ParticleParams::default(),
            ))
            .expect("a particle emitter always fits");
        let point = graph
            .add_node(openember_graph::NodeKind::ParticleEmitter(ParticleParams {
                render: ParticleRender::Point,
                ..ParticleParams::default()
            }))
            .expect("a particle emitter always fits");
        for emitter in [sprite, point] {
            graph
                .add_link(
                    PinRef::new(emitter, Pin::output(PinKind::Emitter)),
                    PinRef::new(simulation, Pin::input(PinKind::Emitter)),
                )
                .expect("the link fits");
        }
        let document = Document::new("two_modes", graph);
        let list = sprites(&document.graph, 0.5, true).expect("sprites");
        let hard = list
            .iter()
            .find(|sprite| sprite.sharpness > 0.9)
            .expect("the point puffs are crisp");
        let soft = list
            .iter()
            .find(|sprite| sprite.sharpness < 0.9)
            .expect("the sprite puffs keep the node's sharpness");
        assert!(
            hard.radius < soft.radius,
            "the dot is smaller: {} against {}",
            hard.radius,
            soft.radius
        );
        assert!(hard.roundness < 0.2, "the dot is square-ish");
    }
}
