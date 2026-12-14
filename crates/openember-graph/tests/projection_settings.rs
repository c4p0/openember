//! The projection presets and the sub-grid rows, as a project stores them.

use openember_core::{ProjectionPreset, SimParams};
use openember_graph::SimulationParams;

fn json_of(params: &SimulationParams) -> String {
    serde_json::to_string(params).expect("encode")
}

#[test]
fn a_default_project_names_the_normal_preset() {
    let node = SimulationParams::default();
    let sim = node.to_sim_params();
    assert_eq!(
        ProjectionPreset::from_settings(sim.pressure_iterations, sim.projection_relax),
        Some(ProjectionPreset::Normal),
        "the default pair must name Normal"
    );
    assert_eq!(node.projection_preset(), Some(ProjectionPreset::Normal));
    // The sub-grid rows start at zero, so an old project steps as it did.
    assert_eq!(sim.subgrid_strength, 0.0);
    assert_eq!(sim.subgrid_scale, 4.0);
    assert_eq!(node.to_sim_params(), SimParams::default());
}

#[test]
fn a_preset_writes_both_numbers() {
    let mut node = SimulationParams::default();
    node.set_projection_preset(ProjectionPreset::Draft);
    assert_eq!(
        node.pressure_iterations,
        ProjectionPreset::Draft.iterations()
    );
    assert_eq!(node.projection_relax, ProjectionPreset::Draft.relax());
    assert_eq!(node.projection_preset(), Some(ProjectionPreset::Draft));
    let sim = node.to_sim_params();
    assert_eq!(
        sim.pressure_iterations,
        ProjectionPreset::Draft.iterations()
    );
    assert_eq!(sim.projection_relax, ProjectionPreset::Draft.relax());

    node.set_projection_preset(ProjectionPreset::High);
    assert_eq!(node.projection_preset(), Some(ProjectionPreset::High));
    assert!(node.pressure_iterations > ProjectionPreset::Normal.iterations());
    assert!(node.projection_relax < 1.0);
}

#[test]
fn the_relaxation_alone_is_held_to_its_range() {
    let mut node = SimulationParams::default();
    node.set_projection_relax(0.0);
    assert_eq!(node.projection_relax, 0.1);
    node.set_projection_relax(4.0);
    assert_eq!(node.projection_relax, 1.0);
    node.set_projection_relax(f32::NAN);
    assert_eq!(node.projection_relax, 1.0);
    // A pair no preset names reads as none of them.
    node.set_projection_relax(0.75);
    assert_eq!(node.projection_preset(), None);
}

#[test]
fn a_round_trip_keeps_the_three_new_values() {
    let mut node = SimulationParams::default();
    node.set_projection_preset(ProjectionPreset::High);
    node.subgrid_strength = 0.35;
    node.subgrid_scale = 6.0;
    let text = json_of(&node);
    let back: SimulationParams = serde_json::from_str(&text).expect("decode");
    assert_eq!(back, node);
    assert_eq!(
        back.pressure_iterations,
        ProjectionPreset::High.iterations()
    );
    assert_eq!(back.projection_relax, ProjectionPreset::High.relax());
    assert_eq!(back.subgrid_strength, 0.35);
    assert_eq!(back.subgrid_scale, 6.0);
}

#[test]
fn a_file_without_the_new_values_loads_with_the_defaults() {
    // A file written before the presets existed: no projection_relax, no
    // sub-grid rows.
    let text = r#"{
        "gravity": [0.0, -9.81, 0.0],
        "buoyancy": 1.0,
        "pressure_iterations": 16,
        "substeps": 2,
        "grid_resolution": 128,
        "frame_rate": 60.0
    }"#;
    let node: SimulationParams = serde_json::from_str(text).expect("decode an old file");
    assert_eq!(node.pressure_iterations, 16);
    assert_eq!(node.projection_relax, 1.0);
    assert_eq!(node.subgrid_strength, 0.0);
    assert_eq!(node.subgrid_scale, 4.0);
    // A count no preset names keeps the depth it always had, so the step is
    // the one that file made.
    assert_eq!(node.projection_preset(), None);
    assert_eq!(openember_core::level_sweeps(16, 1.0), 2);
}
