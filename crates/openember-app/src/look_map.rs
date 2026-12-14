//! Turns the Render node's settings into the renderer's look.

use openember_graph::params::RenderParams;
use openember_render::{LookLight, LookSettings, Pass, ramp_by_name};

/// The azimuth of the key light when the artist has not turned it, in degrees.
pub const DEFAULT_AZIMUTH: f32 = -52.0;
/// The elevation of the key light when the artist has not turned it, in degrees.
pub const DEFAULT_ELEVATION: f32 = 55.0;

/// The look the viewport draws for one Render node.
///
/// `grade: "legacy"` turns the new look off, so the viewport draws exactly what
/// it drew before.
pub fn look_from(params: &RenderParams) -> LookSettings {
    let mut look = LookSettings::fire();
    look.enabled = !params.legacy();
    look.ramp = ramp_by_name(&params.ramp);
    look.tonemap = u32::from(params.tonemap == "filmic");
    look.exposure = params.exposure;
    look.gamma = params.gamma;
    look.bloom = params.bloom_strength;
    look.bloom_threshold = params.bloom_threshold;
    look.dof_focus = params.dof_focus;
    look.dof_strength = params.dof_strength;
    look.background = u32::from(params.background == "gradient");
    look.background_top = params.background_top;
    look.background_bottom = params.background_bottom;
    for (slot, light) in look.lights.iter_mut().zip(params.used_lights()) {
        *slot = LookLight {
            position: light.position,
            radius: light.radius,
            color: light.color,
            strength: light.strength,
        };
    }
    look.iso_threshold = params.iso_threshold;
    // Shadows, self shadow and scattering. Every default here is the value the
    // look already had, so a default Render node draws the same frame.
    look.shadows_on = u32::from(params.shadows);
    look.shadow_strength = params.shadow_strength;
    look.self_shadow = u32::from(params.self_shadow);
    look.self_shadow_strength = params.self_shadow_strength;
    look.smoke_absorption = params.smoke_absorption;
    look.scatter_on = u32::from(params.scattering);
    look.scatter_amount = params.scatter_amount;
    look.light_steps = params.shadow_steps;
    look.emission_ramp_on = u32::from(params.emission_ramp_on);
    look.emission_source = u32::from(params.emission_source == "density");
    look.emission_ramp = params.emission_ramp;
    // The key light keeps `DEFAULT_KEY` unless the artist turns it, so the
    // default frame is bit for bit what 0.11.0 drew.
    if params.light_azimuth != DEFAULT_AZIMUTH || params.light_elevation != DEFAULT_ELEVATION {
        look.key_direction =
            openember_render::direction_from_angles(params.light_azimuth, params.light_elevation);
    }
    look.quality = 1;
    look.pass = Pass::from_name(params.pass_name()).unwrap_or_default().id();
    look
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_render_node_maps_to_the_look() {
        let params = RenderParams {
            ramp: "ember".to_string(),
            tonemap: "filmic".to_string(),
            gamma: 1.8,
            exposure: 2.5,
            dof_focus: 1.4,
            dof_strength: 0.6,
            background: "gradient".to_string(),
            ..RenderParams::default()
        };
        let look = look_from(&params);
        assert!(look.enabled);
        assert_eq!(look.tonemap, 1);
        assert_eq!(look.ramp, openember_render::ember_ramp());
        assert_eq!(look.background, 1);
        assert!((look.gamma - 1.8).abs() < 1e-6);
        assert!((look.dof_strength - 0.6).abs() < 1e-6);
    }

    #[test]
    fn a_default_render_node_draws_the_look_of_before() {
        // `LookSettings::fire()` is the look without any node wired: it holds
        // the old shadow, scattering and emission values. A default Render node
        // must pack the same numbers, so a project saved before 0.12.0 draws
        // the same frame. The indices compared are the ones the new rows own:
        // dof.z/dof.w (shadows on, strength), pass_info.w (light steps),
        // shade_extra.y/z/w (self shadow on, strength, absorption),
        // xform_rot.w/xform_scale.w (scattering on, amount), and 168 to 188
        // (the emission ramp switch, source and four stops).
        let look = look_from(&RenderParams::default());
        let fire = LookSettings::fire();
        let (a, b) = (look.pack(), fire.pack());
        for index in [10, 11, 103, 145, 146, 147, 163, 167, 168, 169] {
            assert_eq!(a[index], b[index], "index {index}");
        }
        for index in 172..188 {
            assert_eq!(a[index], b[index], "index {index}");
        }
        assert_eq!(a[10], 1.0, "shadows are on");
        assert_eq!(a[145], 1.0, "self shadow is on");
        assert_eq!(a[163], 1.0, "scattering is on");
        assert_eq!(a[168], 0.0, "the emission ramp is off");
        assert_eq!(a[103], 0.0, "the light steps come from the quality");
    }

    #[test]
    fn the_light_turns_only_when_the_row_moves() {
        let look = look_from(&RenderParams::default());
        assert_eq!(look.key_direction, LookSettings::fire().key_direction);
        let params = RenderParams {
            light_azimuth: 90.0,
            light_elevation: 10.0,
            ..RenderParams::default()
        };
        let turned = look_from(&params);
        assert_eq!(
            turned.key_direction,
            openember_render::direction_from_angles(90.0, 10.0)
        );
    }

    #[test]
    fn legacy_turns_the_new_look_off() {
        let params = RenderParams {
            grade: "legacy".to_string(),
            ..RenderParams::default()
        };
        let look = look_from(&params);
        assert!(!look.enabled);
        assert_eq!(look.pack()[0], 0.0);
    }

    #[test]
    fn lights_reach_the_look_and_stop_at_eight() {
        let light = openember_graph::params::LightParams {
            position: [0.0, 0.2, 0.0],
            radius: 0.7,
            color: [1.0, 0.5, 0.2],
            strength: 3.0,
        };
        let params = RenderParams {
            lights: vec![light; 10],
            ..RenderParams::default()
        };
        let look = look_from(&params);
        let packed = look.pack();
        assert_eq!(packed[23], 0.7, "radius of the first light");
        assert_eq!(packed[55], 3.0, "strength of the first light");
        assert_eq!(look.lights.len(), 8);
    }
}
