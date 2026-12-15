//! Turns the Render node's settings into the renderer's look.

use openember_graph::params::RenderParams;
use openember_render::{LookLight, LookSettings, Pass, ramp_by_name, ramp_is_blackbody};

/// The look the viewport draws for one Render node.
///
/// `grade: "legacy"` turns the new look off, so the viewport draws exactly what
/// it drew before.
pub fn look_from(params: &RenderParams) -> LookSettings {
    let mut look = LookSettings::fire();
    look.enabled = !params.legacy();
    look.ramp = ramp_by_name(&params.ramp);
    look.ramp_blackbody = u32::from(ramp_is_blackbody(&params.ramp));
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
    look.quality = 1;
    look.pass = Pass::from_name(params.pass_name()).unwrap_or_default().id();
    look
}
