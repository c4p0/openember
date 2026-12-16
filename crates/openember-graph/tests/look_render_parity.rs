//! The render rows of 0.13.0: defaults, old files and saved values.

use openember_graph::params::RenderParams;

/// The rows 0.13.0 added, with the value the renderer draws. These match
/// `openember_render::LookSettings::legacy()` except the phase 3 studio
/// defaults: vignette 0.22, dithering 0.4 and shadow density clamp 0.8.
fn expected_defaults() -> Vec<(&'static str, f32)> {
    vec![
        ("vibrance", 0.0),
        ("brightness", 1.0),
        ("saturation", 1.0),
        ("swizzle", 0.0),
        ("vignette_width", 0.4),
        ("vignette_offset", 0.0),
        ("vignette_roundness", 1.0),
        ("vignette_intensity", 0.22),
        ("dithering", 0.4),
        ("style", 0.0),
        ("pixel_size", 8.0),
        ("quantize_levels", 8.0),
        ("bloom_radius", 1.0),
        ("alpha_blend", 0.0),
        ("emissive_alpha", 0.0),
        ("invert_alpha", 0.0),
        ("shapes_rendering", 1.0),
        ("shapes_masking", 1.0),
        ("invert_shapes_alpha", 0.0),
        ("volume_occlude_particles", 0.0),
        ("particles_occlude_volume", 0.0),
        ("render_volume", 1.0),
        ("render_particles", 1.0),
        ("smoke_range_min", 0.0),
        ("smoke_range_max", 1.0),
        ("flames_range_min", 0.0),
        ("flames_range_max", 1.0),
        ("temperature_range_min", 0.0),
        ("temperature_range_max", 1.0),
        ("depth_min", 0.0),
        ("depth_max", 100.0),
        ("mv_outer_blur", 0.0),
        ("mv_inner_blur", 0.0),
        ("volumetric_shadow_intensity", 1.0),
        ("shapes_shadow_intensity", 1.0),
        ("shadow_density_clamp", 0.8),
        ("smoke_shadow_density", 1.0),
        ("smoke_shadow_intensity", 1.0),
        ("flames_contribution", 0.0),
        ("scattering_radius", 0.0),
        ("scattering_occlusion", 0.0),
        ("shadow_softness", 0.0),
        ("cloud_powder", 0.0),
        ("ao_active", 0.0),
        ("ao_intensity", 0.0),
        ("ao_radius", 1.5),
        ("ao_direct_scale", 1.0),
        ("ao_direct_max", 0.0),
        ("ao_emissive_scale", 1.0),
        ("ao_emissive_max", 0.0),
        ("render_flames", 1.0),
        ("flames_remap_min", 0.0),
        ("flames_remap_max", 1.0),
        ("flames_remap_ramp", 1.0),
        ("flames_remap_clamp", 0.0),
        ("shaping_flames", 1.0),
        ("shaping_density", 1.0),
        ("flames_coloring", 0.0),
        ("flames_translucent", 0.0),
        ("flames_translucent_level", 1.0),
        ("flames_translucent_width", 0.5),
        ("flames_min_limit", 0.0),
        ("flames_density_scale", 1.0),
        ("flames_opacity", 1.0),
        ("render_smoke", 1.0),
        ("smoke_remap_temperature", 0.0),
        ("smoke_remap_min", 0.0),
        ("smoke_remap_max", 1.0),
        ("smoke_remap_ramp", 1.0),
        ("smoke_coloring", 0.0),
        ("smoke_min_limit", 0.0),
        ("smoke_density_clamp", 0.0),
        ("smoke_density_scale", 1.0),
    ]
}

#[test]
fn every_new_row_starts_at_the_value_the_renderer_draws() {
    let params = RenderParams::default();
    let json = serde_json::to_value(&params).expect("the defaults serialise");
    let map = json.as_object().expect("an object");
    for (name, value) in expected_defaults() {
        let found = map.get(name).unwrap_or_else(|| panic!("{name} is missing"));
        let number = found
            .as_f64()
            .unwrap_or_else(|| panic!("{name} is a number"));
        assert!(
            (number - f64::from(value)).abs() < 1.0e-9,
            "{name} starts at {number}, expected {value}"
        );
    }
    // The three colour rows.
    assert_eq!(params.ao_tint, [0.0; 3]);
    assert_eq!(params.flames_colour, [1.0, 0.5, 0.1]);
    assert_eq!(params.smoke_colour, [0.66, 0.68, 0.72]);
}

#[test]
fn an_old_render_node_without_the_new_rows_loads_with_the_defaults() {
    // A file from 0.12.0 holds none of the 0.13.0 keys.
    let json = r#"{"exposure": 1.2, "ramp": "fire", "gamma": 2.2}"#;
    let params: RenderParams = serde_json::from_str(json).expect("the old node loads");
    let expected = RenderParams {
        ramp: "fire".to_string(),
        ..RenderParams::default()
    };
    assert_eq!(params, expected);
    assert_eq!(params.ramp, "fire", "old files keep the artist ramp");
}

#[test]
fn the_three_alpha_modes_round_trip_and_an_old_file_loads_opaque() {
    for mode in 0u32..=2 {
        let params = RenderParams {
            alpha_blend: mode,
            ..RenderParams::default()
        };
        let json = serde_json::to_string(&params).expect("saves");
        let loaded: RenderParams = serde_json::from_str(&json).expect("loads");
        assert_eq!(loaded.alpha_blend, mode);
    }
    let old: RenderParams = serde_json::from_str("{\"exposure\": 1.2}").expect("old loads");
    assert_eq!(old.alpha_blend, 0, "an old file loads as Opaque");
}

#[test]
fn a_saved_project_keeps_the_new_rows() {
    let params = RenderParams {
        vibrance: 0.6,
        brightness: 1.2,
        saturation: 0.4,
        swizzle: 2,
        vignette_width: 0.7,
        vignette_offset: 0.1,
        vignette_roundness: 0.3,
        vignette_intensity: 0.9,
        dithering: 0.5,
        style: 3,
        pixel_size: 6.0,
        quantize_levels: 5.0,
        bloom_radius: 2.0,
        alpha_blend: 1,
        emissive_alpha: 2,
        invert_alpha: 1,
        shapes_rendering: 4,
        shapes_masking: 0.25,
        invert_shapes_alpha: 1,
        volume_occlude_particles: 1,
        particles_occlude_volume: 1,
        render_volume: 0,
        render_particles: 0,
        smoke_range_min: 0.2,
        smoke_range_max: 0.8,
        flames_range_min: 0.1,
        flames_range_max: 0.9,
        temperature_range_min: 0.3,
        temperature_range_max: 0.6,
        depth_min: 5.0,
        depth_max: 40.0,
        mv_outer_blur: 0.4,
        mv_inner_blur: 0.2,
        volumetric_shadow_intensity: 0.5,
        shapes_shadow_intensity: 0.7,
        shadow_density_clamp: 1.5,
        smoke_shadow_density: 2.0,
        smoke_shadow_intensity: 0.3,
        flames_contribution: 0.4,
        scattering_radius: 1.2,
        scattering_occlusion: 0.6,
        shadow_softness: 0.8,
        cloud_powder: 0.3,
        ao_active: 1,
        ao_intensity: 0.7,
        ao_radius: 2.5,
        ao_direct_scale: 0.6,
        ao_direct_max: 0.8,
        ao_emissive_scale: 0.4,
        ao_emissive_max: 0.9,
        ao_tint: [0.2, 0.3, 0.4],
        render_flames: 0,
        flames_remap_min: 0.1,
        flames_remap_max: 0.7,
        flames_remap_ramp: 0.9,
        flames_remap_clamp: 1,
        shaping_flames: 0.8,
        shaping_density: 1.4,
        flames_coloring: 1,
        flames_colour: [0.1, 0.2, 0.9],
        flames_translucent: 1,
        flames_translucent_level: 0.8,
        flames_translucent_width: 0.3,
        flames_min_limit: 0.05,
        flames_density_scale: 1.1,
        flames_opacity: 0.6,
        render_smoke: 0,
        smoke_remap_temperature: 1,
        smoke_remap_min: 0.2,
        smoke_remap_max: 0.9,
        smoke_remap_ramp: 0.7,
        smoke_coloring: 1,
        smoke_colour: [0.3, 0.5, 0.7],
        smoke_min_limit: 0.01,
        smoke_density_clamp: 2.0,
        smoke_density_scale: 0.5,
        ..RenderParams::default()
    };
    let json = serde_json::to_string(&params).expect("saves");
    let loaded: RenderParams = serde_json::from_str(&json).expect("loads");
    assert_eq!(loaded, params);
}
