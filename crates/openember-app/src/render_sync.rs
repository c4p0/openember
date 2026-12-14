//! Keeps the render settings of the Render node and the live look in step.
//!
//! The panel edits the look the viewport draws. The project file stores the
//! Render node, so every frame this module writes the settings the artist
//! touched back into that node. The write only happens when a value differs,
//! so a paused viewport does no work and the saved file holds what is on
//! screen.

use openember_graph::params::RenderParams;
use openember_graph::{Document, NodeId, NodeKind};
use openember_render::LookSettings;

use crate::look_map::{DEFAULT_AZIMUTH, DEFAULT_ELEVATION};

/// The Render node of a document, if it has one.
pub fn render_node(document: &Document) -> Option<NodeId> {
    document
        .graph
        .nodes()
        .iter()
        .find(|node| matches!(node.kind, NodeKind::Render(_)))
        .map(|node| node.id)
}

/// Writes the look's render settings into `params`. True when a value changed.
///
/// The key light is stored as an angle pair. A direction that is still the
/// default writes the default pair, so a document that never turns the light
/// keeps the same numbers as before this setting existed.
pub fn look_to_params(params: &mut RenderParams, look: &LookSettings) -> bool {
    let before = params.clone();
    params.shadows = look.shadows_on > 0;
    params.shadow_strength = look.shadow_strength;
    params.self_shadow = look.self_shadow > 0;
    params.self_shadow_strength = look.self_shadow_strength;
    params.smoke_absorption = look.smoke_absorption;
    params.scattering = look.scatter_on > 0;
    params.scatter_amount = look.scatter_amount;
    params.shadow_steps = look.light_steps;
    params.emission_ramp_on = look.emission_ramp_on > 0;
    params.emission_source = if look.emission_source == 1 {
        "density".to_string()
    } else {
        "temperature".to_string()
    };
    params.emission_ramp = look.emission_ramp;
    params.tonemap = if look.tonemap == 1 { "filmic" } else { "aces" }.to_string();
    params.gamma = look.gamma;
    params.exposure = look.exposure;
    let (azimuth, elevation) = angles_of(look.key_direction);
    params.light_azimuth = azimuth;
    params.light_elevation = elevation;
    params != &before
}

/// Writes the look's render settings into the Render node of `document`. True
/// when a value changed.
pub fn store_into_document(document: &mut Document, look: &LookSettings) -> bool {
    let Some(id) = render_node(document) else {
        return false;
    };
    let Some(node) = document.graph.node_mut(id) else {
        return false;
    };
    let NodeKind::Render(params) = &mut node.kind else {
        return false;
    };
    look_to_params(params, look)
}

/// The azimuth and elevation of a key direction, in degrees. A direction that
/// is the default one gives back the default pair.
pub fn angles_of(direction: [f32; 3]) -> (f32, f32) {
    let [x, y, z] = direction;
    let length = (x * x + y * y + z * z).sqrt();
    if length < 1.0e-6 {
        return (DEFAULT_AZIMUTH, DEFAULT_ELEVATION);
    }
    let elevation = (y / length).clamp(-1.0, 1.0).asin().to_degrees();
    let azimuth = x.atan2(z).to_degrees();
    // The key light of the look ships at a fixed direction. A direction within
    // a millionth of it keeps the plain default pair, so a document that never
    // turns the light holds no drift and loads to the same frame.
    let default = LookSettings::legacy().key_direction;
    let close = (0..3).all(|axis| (direction[axis] - default[axis]).abs() < 1.0e-6);
    if close {
        return (DEFAULT_AZIMUTH, DEFAULT_ELEVATION);
    }
    (azimuth, elevation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openember_graph::Graph;
    use openember_render::direction_from_angles;

    fn document() -> Document {
        let mut graph = Graph::default();
        let _ = graph.add_node(NodeKind::Render(RenderParams::default()));
        Document::new("render test", graph)
    }

    #[test]
    fn an_old_render_node_without_the_new_rows_loads_with_the_defaults() {
        // A file from 0.11.0 holds only the fields that existed then.
        let json = r#"{"exposure": 1.2, "ramp": "fire", "gamma": 2.2}"#;
        let params: RenderParams = serde_json::from_str(json).expect("old node loads");
        assert!(params.shadows);
        assert_eq!(params.shadow_strength, 1.0);
        assert!(params.self_shadow);
        assert_eq!(params.self_shadow_strength, 1.0);
        assert_eq!(params.smoke_absorption, 0.0);
        assert!(params.scattering);
        assert_eq!(params.scatter_amount, 1.0);
        assert_eq!(params.shadow_steps, 0);
        assert!(!params.emission_ramp_on);
        assert_eq!(params.emission_source, "temperature");
        assert_eq!(params.light_azimuth, DEFAULT_AZIMUTH);
        assert_eq!(params.light_elevation, DEFAULT_ELEVATION);
        assert_eq!(params.emission_ramp, openember_render::emission_stops());
    }

    #[test]
    fn the_render_settings_come_back_from_a_saved_project() {
        let mut document = document();
        let id = render_node(&document).expect("a render node");
        let NodeKind::Render(params) = &mut document.graph.node_mut(id).unwrap().kind else {
            panic!("the node is a render node");
        };
        params.shadows = false;
        params.shadow_strength = 0.25;
        params.self_shadow_strength = 0.5;
        params.smoke_absorption = 1.5;
        params.scattering = false;
        params.scatter_amount = 2.5;
        params.shadow_steps = 4;
        params.emission_ramp_on = true;
        params.emission_source = "density".to_string();
        params.emission_ramp[1] = [0.2, 0.4, 0.9, 0.4];
        params.light_azimuth = 120.0;
        params.light_elevation = 20.0;

        let path = std::env::temp_dir().join(format!(
            "openember-render-sync-{}-{}.ember",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        document.save(&path).expect("saves");
        let mut loaded = Document::load(&path).expect("loads");
        let _ = std::fs::remove_file(&path);
        let id = render_node(&loaded).expect("a render node");
        let node = loaded.graph.node_mut(id).unwrap();
        let NodeKind::Render(params) = &node.kind else {
            panic!("the node is a render node");
        };
        assert!(!params.shadows);
        assert_eq!(params.shadow_strength, 0.25);
        assert_eq!(params.self_shadow_strength, 0.5);
        assert_eq!(params.smoke_absorption, 1.5);
        assert!(!params.scattering);
        assert_eq!(params.scatter_amount, 2.5);
        assert_eq!(params.shadow_steps, 4);
        assert!(params.emission_ramp_on);
        assert_eq!(params.emission_source, "density");
        assert_eq!(params.emission_ramp[1], [0.2, 0.4, 0.9, 0.4]);
        assert_eq!(params.light_azimuth, 120.0);
        assert_eq!(params.light_elevation, 20.0);
    }

    #[test]
    fn the_default_look_leaves_the_default_node_alone() {
        let mut document = document();
        // A look built the way the viewport builds it from a default node.
        let look = crate::look_map::look_from(&RenderParams::default());
        assert!(
            !store_into_document(&mut document, &look),
            "a default look writes nothing"
        );
    }

    #[test]
    fn a_changed_look_reaches_the_project_and_comes_back() {
        let mut document = document();
        let mut look = crate::look_map::look_from(&RenderParams::default());
        look.shadows_on = 0;
        look.shadow_strength = 0.4;
        look.self_shadow = 0;
        look.smoke_absorption = 2.0;
        look.scatter_on = 0;
        look.scatter_amount = 0.5;
        look.light_steps = 6;
        look.emission_ramp_on = 1;
        look.emission_source = 1;
        look.emission_ramp[2] = [0.1, 0.9, 0.2, 0.8];
        look.key_direction = direction_from_angles(30.0, 10.0);
        look.gamma = 1.7;
        look.exposure = 0.5;
        look.tonemap = 1;

        assert!(store_into_document(&mut document, &look));

        let id = render_node(&document).expect("a render node");
        let NodeKind::Render(params) = &document.graph.node_mut(id).unwrap().kind else {
            panic!("the node is a render node");
        };
        let saved = params.clone();
        let reloaded = crate::look_map::look_from(&saved);
        assert_eq!(reloaded.shadows_on, 0);
        assert!((reloaded.shadow_strength - 0.4).abs() < 1.0e-6);
        assert_eq!(reloaded.self_shadow, 0);
        assert!((reloaded.smoke_absorption - 2.0).abs() < 1.0e-6);
        assert_eq!(reloaded.scatter_on, 0);
        assert!((reloaded.scatter_amount - 0.5).abs() < 1.0e-6);
        assert_eq!(reloaded.light_steps, 6);
        assert_eq!(reloaded.emission_ramp_on, 1);
        assert_eq!(reloaded.emission_source, 1);
        assert_eq!(reloaded.emission_ramp[2], [0.1, 0.9, 0.2, 0.8]);
        assert!((reloaded.gamma - 1.7).abs() < 1.0e-6);
        assert!((reloaded.exposure - 0.5).abs() < 1.0e-6);
        assert_eq!(reloaded.tonemap, 1);
        let wanted = direction_from_angles(30.0, 10.0);
        for axis in 0..3 {
            assert!(
                (reloaded.key_direction[axis] - wanted[axis]).abs() < 1.0e-4,
                "the saved light turns with the row"
            );
        }
    }

    #[test]
    fn a_turned_light_keeps_its_angles() {
        let (azimuth, elevation) = angles_of(direction_from_angles(137.0, 21.0));
        assert!((azimuth - 137.0).abs() < 1.0e-3);
        assert!((elevation - 21.0).abs() < 1.0e-3);
        // The shipped key light is not exactly the default angle pair, so the
        // pair from the direction comes back as the default pair.
        let (azimuth, elevation) = angles_of(LookSettings::legacy().key_direction);
        assert_eq!(azimuth, DEFAULT_AZIMUTH);
        assert_eq!(elevation, DEFAULT_ELEVATION);
    }
}
