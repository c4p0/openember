//! The Blend node: its defaults, and an old scene that saves back unchanged.

use openember_graph::{BlendParams, Document, Graph, NodeKind, VolumeBlend};

#[test]
fn a_scene_without_a_blend_saves_back_to_the_same_bytes() {
    let graph = Graph::default();
    let document = Document::new("plain", graph);
    let before = document.to_json().expect("saved");
    assert!(
        !before.contains("\"blend\""),
        "a scene with no Blend node writes no blend key"
    );
    let loaded = Document::parse_json(&before).expect("loaded");
    let after = loaded.to_json().expect("saved again");
    assert_eq!(before, after, "an old scene changes when it is saved again");
}

#[test]
fn a_blend_writes_its_three_fields_and_reads_them_back() {
    let mut graph = Graph::default();
    graph
        .add_node(NodeKind::Blend(BlendParams {
            on: true,
            mode: VolumeBlend::Add,
            factor: 0.25,
        }))
        .expect("a blend");
    let document = Document::new("blended", graph);
    let text = document.to_json().expect("saved");
    let loaded = Document::parse_json(&text).expect("loaded");
    let node = loaded
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Blend(params) => Some(params.clone()),
            _ => None,
        })
        .expect("the blend is back");
    assert!(node.on);
    assert_eq!(node.mode, VolumeBlend::Add);
    assert!((node.factor - 0.25).abs() < 1.0e-6);
    assert_eq!(loaded.to_json().expect("again"), text);
}

#[test]
fn a_blend_defaults_to_mix_and_runs() {
    let params = BlendParams::default();
    assert!(params.on);
    assert_eq!(params.mode, VolumeBlend::Mix);
    assert!((params.factor_or_default() - 0.5).abs() < 1.0e-6);
    // A factor outside the range is held to it, the same as the shader does.
    let wide = BlendParams {
        factor: 4.0,
        ..BlendParams::default()
    };
    assert!((wide.factor_or_default() - 1.0).abs() < 1.0e-6);
}
