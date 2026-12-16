//! The graded look: packing, the legacy switch, the tone curve, bloom, lights
//! and the quality setting.

use openember_render::{LookLight, LookSettings, bloom_weight, primary_steps, ramp_by_name};

fn light(position: [f32; 3], radius: f32) -> LookLight {
    LookLight {
        position,
        radius,
        color: [1.0, 0.5, 0.25],
        strength: 2.0,
    }
}

#[test]
fn the_look_reaches_the_uniform_block() {
    let mut look = LookSettings::fire();
    look.exposure = 1.5;
    look.gamma = 1.9;
    look.bloom = 0.3;
    look.bloom_threshold = 0.8;
    look.dof_focus = 1.7;
    look.dof_strength = 0.4;
    look.tonemap = 1;
    look.background = 1;
    look.quality = 0;
    look.pass = 4;
    look.velocity_scale = 2.5;
    look.pressure_scale = 0.5;
    look.iso_threshold = 0.42;
    look.shade_gain = 3.0;
    look.lights[0] = light([0.1, 0.2, 0.3], 0.6);
    let packed = look.pack();
    assert_eq!(packed.len(), openember_render::LOOK_FLOATS);
    assert_eq!(packed[0], 1.0, "enabled");
    assert_eq!(packed[1], 1.0, "filmic");
    assert_eq!(packed[2], 1.0, "gradient");
    assert_eq!(packed[3], 0.0, "low quality");
    assert_eq!(packed[4], 1.5, "exposure");
    assert_eq!(packed[5], 1.9, "gamma");
    assert_eq!(packed[6], 0.3, "bloom");
    assert_eq!(packed[7], 0.8, "bloom threshold");
    assert_eq!(packed[8], 1.7, "focus");
    assert_eq!(packed[9], 0.4, "blur");
    assert_eq!(&packed[20..23], &[0.1, 0.2, 0.3], "light position");
    assert_eq!(packed[23], 0.6, "light radius");
    assert_eq!(packed[55], 2.0, "light strength");
    assert_eq!(packed[104], 0.42, "isosurface threshold");
    assert_eq!(packed[105], 3.0, "shaded gain");
    assert_eq!(
        &packed[84..88],
        &[700.0, 0.0, 0.0, 0.0],
        "blackbody ramp point"
    );
    assert_eq!(packed[340], 1.0, "blackbody ramp on");
    // The last vec4 carries the pass id, the two data-pass scales and the
    // short light march steps.
    assert_eq!(&packed[100..104], &[4.0, 2.5, 0.5, 40.0], "pass info");
}

#[test]
fn legacy_selects_the_old_path() {
    let legacy = LookSettings::legacy();
    assert!(!legacy.enabled);
    assert_eq!(legacy.pack()[0], 0.0);
    assert_eq!(legacy.pack()[9], 0.0, "no depth of field");
    let graded = LookSettings::fire();
    assert!(graded.enabled);
    assert_eq!(graded.pack()[0], 1.0);
}

#[test]
fn exposure_and_gamma_change_the_graded_value() {
    let mut look = LookSettings::fire();
    look.exposure = 0.0;
    let base = look.grade([0.4, 0.4, 0.4]);
    look.exposure = 1.0;
    let brighter = look.grade([0.4, 0.4, 0.4]);
    assert!(brighter[0] > base[0] + 0.01, "{base:?} vs {brighter:?}");

    look.exposure = 0.0;
    look.gamma = 1.0;
    let linear = look.grade([0.4, 0.4, 0.4]);
    look.gamma = 2.2;
    let display = look.grade([0.4, 0.4, 0.4]);
    assert!(display[0] > linear[0], "gamma lifts the mid tone");
    // The curve stays monotonic with gamma on.
    let mut previous = -1.0;
    for step in 0..=20 {
        let value = look.grade([step as f32 * 0.1, 0.0, 0.0])[0];
        assert!(value >= previous, "not monotonic at {step}");
        previous = value;
    }
}

#[test]
fn bloom_leaves_black_alone() {
    assert_eq!(bloom_weight(0.0, 1.0), 0.0);
    assert_eq!(bloom_weight(0.0, 0.0), 0.0);
    assert!(bloom_weight(4.0, 1.0) > 0.0);
}

#[test]
fn a_light_beyond_its_radius_adds_nothing() {
    let mut look = LookSettings::fire();
    look.lights[0] = light([0.0, 0.0, 0.0], 0.5);
    assert!(look.light_at([0.0, 0.0, 0.0])[0] > 1.0, "at the centre");
    assert!(
        look.light_at([0.25, 0.0, 0.0])[0] > 0.0,
        "inside the radius"
    );
    assert_eq!(
        look.light_at([0.6, 0.0, 0.0]),
        [0.0; 3],
        "outside the radius"
    );
    look.lights[0].radius = 0.0;
    assert_eq!(
        look.light_at([0.0, 0.0, 0.0]),
        [0.0; 3],
        "a light with no radius"
    );
}

#[test]
fn quality_low_is_cheaper_than_high() {
    let mut look = LookSettings::fire();
    look.quality = 0;
    let low = primary_steps(&look, 1.0, false);
    look.quality = 1;
    let high = primary_steps(&look, 1.0, false);
    assert!(low[0] < high[0], "primary steps {} vs {}", low[0], high[0]);
    assert!(low[1] < high[1], "shadow steps {} vs {}", low[1], high[1]);
    assert!(
        low[3] < high[3],
        "long shadow steps {} vs {}",
        low[3],
        high[3]
    );
}

#[test]
fn the_ramp_names_map_to_three_ramps() {
    assert_ne!(ramp_by_name("fire"), ramp_by_name("smoke"));
    assert_ne!(ramp_by_name("ember"), ramp_by_name("smoke"));
    assert_eq!(ramp_by_name("nonsense"), ramp_by_name("blackbody"));
    assert_eq!(
        ramp_by_name("blackbody"),
        openember_render::blackbody_ramp()
    );
    assert_eq!(ramp_by_name("fire"), openember_render::fire_ramp());
}

#[test]
fn the_sky_runs_down_the_frame_from_the_top_stop_to_the_bottom_stop() {
    let top = [1.0, 0.05, 0.05];
    let horizon = [1.0, 1.0, 1.0];
    let bottom = [0.02, 0.02, 0.8];
    // With the horizon on the middle row the top colour sits at the top of the
    // frame, the horizon colour on the horizon line and the bottom colour below.
    let close = |left: [f32; 3], right: [f32; 3]| {
        (0..3).all(|channel| (left[channel] - right[channel]).abs() < 1.0e-5)
    };
    let first = openember_render::sky_colour(top, horizon, bottom, 0.0, 0.5);
    let middle = openember_render::sky_colour(top, horizon, bottom, 0.5, 0.5);
    let last = openember_render::sky_colour(top, horizon, bottom, 1.0, 0.5);
    assert!(
        close(first, top),
        "the top row is the top colour, got {first:?}"
    );
    assert!(
        close(middle, horizon),
        "the horizon row is the horizon colour"
    );
    assert!(close(last, bottom), "the bottom row is the bottom colour");
    let near_top = openember_render::sky_colour(top, horizon, bottom, 0.1, 0.5);
    assert!(
        near_top[0] > near_top[2],
        "a pixel near the top is warmer than it is cool: {near_top:?}"
    );
    // The horizon may sit low in the frame, and the order must not change.
    let low = openember_render::sky_colour(top, horizon, bottom, 0.0, 0.7);
    assert!(close(low, top), "the top of the frame stays the top colour");
}

#[test]
fn the_shade_node_sets_the_march_length() {
    let mut look = openember_render::LookSettings::fire();
    let auto = openember_render::primary_steps(&look, 1.0, false);
    look.shade_on = 1;
    look.shade_steps = 48;
    let fixed = openember_render::primary_steps(&look, 1.0, false);
    assert_eq!(fixed[0], 48.0, "the node's step count wins");
    look.shade_steps = 0;
    look.shade_on = 0;
    assert_eq!(
        openember_render::primary_steps(&look, 1.0, false),
        auto,
        "no node leaves the quality steps alone"
    );
}

#[test]
fn eight_lights_reach_the_shader_block() {
    use openember_render::{LookLight, LookSettings, MAX_LIGHTS};
    assert_eq!(MAX_LIGHTS, 8);
    let mut look = LookSettings::default();
    for (index, slot) in look.lights.iter_mut().enumerate() {
        *slot = LookLight {
            position: [index as f32, 0.0, 0.0],
            radius: 1.0,
            color: [1.0, 0.0, 0.0],
            strength: index as f32 + 1.0,
        };
    }
    let packed = look.pack();
    // The light block starts at vec4 5: eight positions, then eight colours.
    for index in 0..MAX_LIGHTS {
        assert!(
            (packed[20 + index * 4] - index as f32).abs() < 1.0e-6,
            "position {index}"
        );
        assert!(
            (packed[20 + MAX_LIGHTS * 4 + index * 4 + 3] - (index as f32 + 1.0)).abs() < 1.0e-6,
            "strength {index}"
        );
    }
}
