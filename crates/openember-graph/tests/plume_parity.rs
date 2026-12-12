//! The plume graph compiles to the numbers the app uses today.

use openember_io::parse_scene;
use openember_ui::ScenePreset;

#[test]
fn the_plume_graph_matches_the_app_preset_field_by_field() {
    let compiled = openember_graph::presets::plume_document()
        .compile()
        .expect("the plume graph compiles");
    let expected = ScenePreset::Plume.params();
    let got = compiled.params;

    assert_eq!(got.dt, expected.dt, "dt");
    assert_eq!(got.substeps, expected.substeps, "substeps");
    assert_eq!(got.buoyancy, expected.buoyancy, "buoyancy");
    assert_eq!(got.vorticity, expected.vorticity, "vorticity");
    assert_eq!(got.cooling, expected.cooling, "cooling");
    assert_eq!(
        got.ambient_temperature, expected.ambient_temperature,
        "ambient_temperature"
    );
    assert_eq!(
        got.density_dissipation, expected.density_dissipation,
        "density_dissipation"
    );
    assert_eq!(got.gravity, expected.gravity, "gravity");
    assert_eq!(got.wind, expected.wind, "wind");
    assert_eq!(
        got.ignition_temperature, expected.ignition_temperature,
        "ignition_temperature"
    );
    assert_eq!(got.turbulence, expected.turbulence, "turbulence");
    assert_eq!(
        got.velocity_damping, expected.velocity_damping,
        "velocity_damping"
    );
    assert_eq!(
        got.pressure_iterations, expected.pressure_iterations,
        "pressure_iterations"
    );
    assert_eq!(got.mac_cormack, expected.mac_cormack, "mac_cormack");
    assert_eq!(
        got.turbulence_seed, expected.turbulence_seed,
        "turbulence_seed"
    );
    assert_eq!(
        got.adaptive_substeps, expected.adaptive_substeps,
        "adaptive_substeps"
    );
    assert_eq!(got.burner_holes, expected.burner_holes, "burner_holes");
    assert_eq!(
        got.burner_spacing, expected.burner_spacing,
        "burner_spacing"
    );
    assert_eq!(got.confinement, expected.confinement, "confinement");

    // The same 18 fields, in one compare.
    assert_eq!(got, expected);
    assert_eq!(compiled.resolution, 128);
}

#[test]
fn the_plume_graph_matches_the_shipped_scene_file() {
    let scene = parse_scene(include_str!("../../../presets/plume.json")).expect("read the preset");
    let compiled = openember_graph::presets::plume_document()
        .compile()
        .expect("the plume graph compiles");
    assert_eq!(compiled.params, scene.sim.to_params());
    assert_eq!(compiled.render.exposure, scene.render.exposure, "exposure");
    assert_eq!(
        compiled.render.blackbody_ramp_position, scene.render.fire_threshold,
        "blackbody ramp position"
    );
    assert_eq!(
        compiled.render.emission_strength, scene.render.emission,
        "emission"
    );
}

#[test]
fn the_plume_graph_carries_the_app_source() {
    let source = ScenePreset::Plume.source(0);
    let compiled = openember_graph::presets::plume_document()
        .compile()
        .expect("the plume graph compiles");
    assert_eq!(compiled.emitters.len(), 1);
    let emitter = &compiled.emitters[0];
    // Fuel no longer carries the temperature, so the graph holds the old
    // product as its fuel: the density the solver injects is the same load.
    assert_eq!(emitter.fuel, source.noise * source.heat);
    assert_eq!(
        emitter.temperature, source.heat,
        "the heat is its own channel"
    );
    assert_eq!(emitter.shape.position, source.origin);
    assert_eq!(emitter.shape.radius, source.radius);
    assert_eq!(emitter.start_time, 0.0);
    assert_eq!(emitter.duration, None, "the plume burns for the whole run");
}
