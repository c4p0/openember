//! The pass lives in the scene JSON, so a reload draws the same pass.

use openember_graph::document::Document;
use openember_graph::presets;

fn render_params(document: &Document) -> openember_graph::RenderParams {
    document
        .graph
        .nodes()
        .iter()
        .find_map(|node| match &node.kind {
            openember_graph::NodeKind::Render(params) => Some(params.clone()),
            _ => None,
        })
        .expect("a render node")
}

#[test]
fn a_pass_round_trips_through_scene_json() {
    let mut document = presets::plume_document();
    assert!(document.graph.set_render_pass("temperature"));
    let text = document.to_json().expect("json");
    assert!(text.contains("\"pass\": \"temperature\""));
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(render_params(&back).pass_name(), "temperature");
    assert_eq!(back, document);
}

#[test]
fn a_scene_without_a_pass_loads_as_beauty() {
    let document = presets::plume_document();
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    let nodes = json["graph"]["nodes"].as_array_mut().expect("nodes");
    for node in nodes {
        if node["type"] == "render" {
            node.as_object_mut().expect("object").remove("pass");
        }
    }
    let back = Document::parse_json(&json.to_string()).expect("parse");
    assert_eq!(render_params(&back).pass_name(), "beauty");
}

#[test]
fn an_unknown_pass_name_falls_back_to_beauty() {
    let mut document = presets::plume_document();
    assert!(document.graph.set_render_pass("hologram"));
    assert_eq!(render_params(&document).pass_name(), "beauty");
    assert!(!openember_graph::Graph::default().set_render_pass("matte"));
}
