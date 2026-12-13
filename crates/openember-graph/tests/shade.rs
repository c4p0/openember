//! The Volume Shade node, its JSON and the look it feeds.

use openember_graph::presets::graph_preset;
use openember_graph::{NodeKind, PinKind, ShadeParams};

#[test]
fn the_node_is_in_the_catalogue_with_a_scene_pin() {
    let node = NodeKind::catalogue()
        .into_iter()
        .find(|kind| kind.label() == "Volume Shade")
        .expect("Volume Shade is in the catalogue");
    assert_eq!(node.outputs(), &[PinKind::Scene], "it writes a scene");
}

#[test]
fn the_defaults_keep_todays_material() {
    let shade = ShadeParams::default();
    assert_eq!(shade.albedo, [0.66, 0.68, 0.72]);
    assert_eq!(shade.scatter, 1.0, "the same scatter as before");
    assert_eq!(shade.shadow_density, 1.0);
    assert_eq!(shade.emission_scale, 1.0);
    assert_eq!(shade.steps, 0, "0 picks steps from the quality setting");
    assert!(shade.jitter);
}

#[test]
fn the_step_count_is_held_to_a_useful_range() {
    let twelve = ShadeParams {
        steps: 12,
        ..ShadeParams::default()
    };
    assert_eq!(twelve.steps_or_zero(), 12);
    let huge = ShadeParams {
        steps: 5000,
        ..ShadeParams::default()
    };
    assert_eq!(huge.steps_or_zero(), 512);
    let auto = ShadeParams::default();
    assert_eq!(auto.steps_or_zero(), 0, "auto stays auto");
}

#[test]
fn the_summary_names_the_steps_and_the_jitter() {
    let auto = ShadeParams::default();
    assert!(auto.summary().contains("auto steps"));
    assert!(auto.summary().contains("jitter"));
    let fixed = ShadeParams {
        steps: 64,
        jitter: false,
        ..ShadeParams::default()
    };
    assert!(fixed.summary().contains("64 steps"));
    assert!(fixed.summary().contains("steady"));
}

#[test]
fn the_shade_node_saves_and_loads() {
    let mut document = graph_preset("dusk_plume").expect("the preset");
    let shade = document
        .graph
        .add_node(NodeKind::VolumeShade(ShadeParams {
            albedo: [0.2, 0.4, 0.9],
            steps: 32,
            ..ShadeParams::default()
        }))
        .expect("a shade node");
    assert!(shade.0 > 0);
    let text = serde_json::to_string(&document).expect("save");
    let back: openember_graph::Document = serde_json::from_str(&text).expect("load");
    let saved: Vec<_> = back
        .graph
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::VolumeShade(params) => Some(params.clone()),
            _ => None,
        })
        .collect();
    assert!(
        saved
            .iter()
            .any(|shade| shade.albedo == [0.2, 0.4, 0.9] && shade.steps == 32),
        "the shade node is saved: {saved:?}"
    );
}

#[test]
fn an_old_scene_has_no_shade_node() {
    let document = graph_preset("pulse_rate").expect("an older preset");
    assert!(
        !document
            .graph
            .nodes()
            .iter()
            .any(|node| matches!(node.kind, NodeKind::VolumeShade(_)))
    );
}
