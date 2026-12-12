//! Unit tests for the export scene source, kept out of the module file.
//!
//! Included by `export_source.rs` as `mod tests`.

use super::*;
use openember_graph::presets;

#[test]
fn a_plume_document_compiles_at_128() {
    assert_eq!(
        presets::plume_document()
            .compile()
            .expect("compile")
            .resolution,
        128
    );
}

#[test]
fn a_keyed_value_reaches_the_export_frame() {
    use openember_graph::Timeline;
    let mut timeline = Timeline::default();
    timeline.set_key("sim.buoyancy", 0, 0.5);
    timeline.set_key("sim.buoyancy", 10, 5.0);
    timeline.set_key("render.exposure", 0, 1.0);
    timeline.set_key("render.exposure", 10, 3.0);
    let mut sim = openember_core::SimParams::default();
    let mut knobs = openember_ui::RenderKnobs {
        exposure: 0.0,
        white_point: 8.0,
        bloom: 0.0,
        bloom_threshold: 1.0,
        smoke_sigma: 5.0,
        emission: 0.0,
        fire_threshold: 1.0,
        iso_threshold: 0.35,
        detail: 1.0,
    };
    let mut look = LookSettings::default();
    crate::keyed_params::apply(&timeline, 5, &mut sim, &mut knobs, &mut look);
    assert!(
        (sim.buoyancy - 2.75).abs() < 1e-5,
        "half way: {}",
        sim.buoyancy
    );
    assert!((look.exposure - 2.0).abs() < 1e-5);
    let mut settings = RenderSettings::default();
    crate::keyed_params::apply_render_settings(&timeline, 10, &mut settings);
    assert!((settings.exposure - 3.0).abs() < 1e-5);
}

#[test]
fn the_export_settings_keep_their_size() {
    let settings = ExportSettings {
        width: 64,
        height: 36,
        ..Default::default()
    };
    assert_eq!(settings.width, 64);
    assert_eq!(settings.height, 36);
}
