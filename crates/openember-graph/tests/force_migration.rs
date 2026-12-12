//! Old force kinds and the document version.

use openember_graph::document::{DOCUMENT_VERSION, Document};
use openember_graph::presets::{self, graph_preset};
use openember_graph::{ForceKind, NodeKind};

/// A version 1 file: the old kind names, and `attract` for the pull.
fn old_file(kind: &str, attract: bool) -> String {
    let document = presets::wind_gust_document();
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    json["version"] = serde_json::json!(1);
    // Force fields live on the node itself, with `kind` as the discriminator.
    for node in json["graph"]["nodes"].as_array_mut().expect("nodes") {
        if node.get("axis").is_some() && node.get("direction").is_some() {
            node["kind"] = serde_json::json!(kind);
            node["attract"] = serde_json::json!(attract);
        }
    }
    json.to_string()
}

fn force_kind(text: &str) -> ForceKind {
    let document = Document::parse_json(text).expect("the old file loads");
    let force = document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Force(_)))
        .expect("the file has a force");
    let NodeKind::Force(params) = &force.kind else {
        panic!("not a force");
    };
    params.kind
}

#[test]
fn old_noise_kind_loads_as_turbulence() {
    assert_eq!(force_kind(&old_file("noise", false)), ForceKind::Turbulence);
}

#[test]
fn old_point_kind_loads_as_vortex_with_a_pull() {
    let document = Document::parse_json(&old_file("point", true)).expect("loads");
    let force = document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            NodeKind::Force(params) => Some(*params),
            _ => None,
        })
        .expect("a force");
    assert_eq!(force.kind, ForceKind::Vortex);
    assert_eq!(force.pull_amount(), -1.0, "attract becomes a pull inwards");
}

#[test]
fn old_directional_kind_loads_as_wind() {
    assert_eq!(force_kind(&old_file("directional", false)), ForceKind::Wind);
}

#[test]
fn old_scene_without_forces_still_loads() {
    let document = Document::parse_json(&old_file("noise", false)).expect("loads");
    assert_eq!(document.version, DOCUMENT_VERSION);
    assert_eq!(DOCUMENT_VERSION, 2);
    // Saving writes the new version, and the file reads back unchanged.
    let text = document.to_json().expect("json");
    assert!(text.contains("\"version\": 2"), "writes version 2");
    let back = Document::parse_json(&text).expect("re-reads");
    assert_eq!(back, document);
}

#[test]
fn the_two_force_presets_carry_their_kind() {
    let wind = graph_preset("wind_bent_flame").expect("wind preset");
    let compiled = wind.compile().expect("compiles");
    assert_eq!(compiled.forces[0].kind, ForceKind::Wind);

    let vortex = graph_preset("vortex_spin").expect("vortex preset");
    let compiled = vortex.compile().expect("compiles");
    assert_eq!(compiled.forces[0].kind, ForceKind::Vortex);
    assert!(compiled.forces[0].pull < 0.0, "the vortex pulls inwards");
}
