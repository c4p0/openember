//! Key curves and the timeline section of the scene JSON.

use openember_graph::document::Document;
use openember_graph::presets;
use openember_graph::{Interpolation, Timeline};

fn curve(kind: Interpolation) -> Timeline {
    let mut timeline = Timeline::default();
    timeline.set_key("sim.buoyancy", 0, 0.0);
    timeline.set_key("sim.buoyancy", 10, 10.0);
    timeline.set_interpolation("sim.buoyancy", 0, kind);
    timeline
}

#[test]
fn a_linear_curve_is_straight_between_keys() {
    let timeline = curve(Interpolation::Linear);
    assert_eq!(timeline.value("sim.buoyancy", 0.0), Some(0.0));
    assert_eq!(timeline.value("sim.buoyancy", 10.0), Some(10.0));
    assert!((timeline.value("sim.buoyancy", 5.0).unwrap() - 5.0).abs() < 1e-6);
    assert!((timeline.value("sim.buoyancy", 2.5).unwrap() - 2.5).abs() < 1e-6);
}

#[test]
fn a_smooth_curve_eases_at_both_ends() {
    let timeline = curve(Interpolation::Smooth);
    assert!((timeline.value("sim.buoyancy", 5.0).unwrap() - 5.0).abs() < 1e-6);
    // A quarter of the way is below the straight line, three quarters above it.
    let quarter = timeline.value("sim.buoyancy", 2.5).unwrap();
    let three = timeline.value("sim.buoyancy", 7.5).unwrap();
    assert!(quarter < 2.5, "eases in: {quarter}");
    assert!(three > 7.5, "eases out: {three}");
}

#[test]
fn a_step_curve_holds_until_the_next_key() {
    let timeline = curve(Interpolation::Step);
    assert_eq!(timeline.value("sim.buoyancy", 0.0), Some(0.0));
    assert_eq!(timeline.value("sim.buoyancy", 9.0), Some(0.0));
    assert_eq!(timeline.value("sim.buoyancy", 10.0), Some(10.0));
    // Outside the keys the nearest value holds.
    assert_eq!(timeline.value("sim.buoyancy", 99.0), Some(10.0));
    assert_eq!(timeline.value("other.path", 3.0), None);
}

#[test]
fn a_scrub_past_the_end_is_clamped() {
    let timeline = Timeline {
        start: 10,
        end: 20,
        ..Timeline::default()
    };
    assert_eq!(timeline.clamp(0.0), 10);
    assert_eq!(timeline.clamp(15.4), 15);
    assert_eq!(timeline.clamp(400.0), 20);
    assert_eq!(timeline.frame_count(), 11);
}

#[test]
fn keys_round_trip_through_scene_json() {
    let mut document = presets::plume_document();
    document.timeline.start = 0;
    document.timeline.end = 47;
    document.timeline.fps = 30;
    document.timeline.looping = true;
    document.timeline.set_key("sim.buoyancy", 0, 0.2);
    document.timeline.set_key("sim.buoyancy", 24, 2.4);
    document
        .timeline
        .set_interpolation("sim.buoyancy", 0, Interpolation::Smooth);
    document.timeline.set_key("render.exposure", 12, 2.5);
    document
        .timeline
        .set_interpolation("render.exposure", 12, Interpolation::Step);

    let text = document.to_json().expect("json");
    let back = Document::parse_json(&text).expect("parse");
    assert_eq!(back, document);
    assert_eq!(
        back.timeline.keyed_paths(),
        vec!["render.exposure", "sim.buoyancy"]
    );
    assert_eq!(
        back.timeline.keys_of("sim.buoyancy")[0].interpolation,
        Interpolation::Smooth
    );
    assert!(back.timeline.has_key_at("sim.buoyancy", 24));
}

#[test]
fn an_old_scene_without_a_timeline_loads_unchanged() {
    let document = presets::plume_document();
    let mut json: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("json")).expect("value");
    json.as_object_mut().expect("object").remove("timeline");
    let back = Document::parse_json(&json.to_string()).expect("parse");
    assert_eq!(back.timeline, Timeline::default());
    assert!(back.timeline.keys.is_empty());
}
