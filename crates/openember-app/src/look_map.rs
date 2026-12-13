//! Turns the Render node's settings into the renderer's look.

use openember_graph::params::RenderParams;
use openember_render::{LookLight, LookSettings, Pass, ramp_by_name};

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
